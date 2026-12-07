package massif.mod;

import java.io.IOException;
import java.io.UncheckedIOException;
import java.lang.ProcessBuilder.Redirect;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import net.minecraft.SharedConstants;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.screens.TitleScreen;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.client.player.LocalPlayer;
import net.minecraft.client.server.IntegratedServer;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.gizmos.GizmoStyle;
import net.minecraft.gizmos.Gizmos;
import net.minecraft.network.chat.Component;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.PalettedContainerFactory;
import net.minecraft.world.level.chunk.PalettedContainerRO;
import net.minecraft.world.level.storage.LevelResource;
import net.minecraft.world.phys.AABB;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * The live link between the world being played and Massif. G asks Massif for the land around the player
 * (Massif opens on it, or a Massif linked already moves to it); from then on each change made in Massif comes
 * back as it is made, and is either written into the world at once (Live, each change undoable) or shown to the
 * player only, highlighted, until Apply or Discard (Preview). Singleplayer: the world is written on the
 * integrated server's thread.
 */
public final class Bridge {
	private static final Logger LOG = LoggerFactory.getLogger("massif");
	/** Chunks asked of Massif each side of the player's: 33 × 33 chunks, 528 blocks a side. */
	static final int RADIUS = 16;
	private static final int UNDOS = 50, COLUMNS = 4096, LIVE_COLOR = 0x5BD16E, PREVIEW_COLOR = 0x4FA3FF;
	private static final long FLASH = 3000;
	private static final ExecutorService DIFFS = Executors.newSingleThreadExecutor(r -> {
		Thread t = new Thread(r, "Massif link");
		t.setDaemon(true);
		return t;
	});

	enum Mode { LIVE, PREVIEW }

	static Bridge current;
	/** Massif, as the game launched it: told of a new request through the file while it runs. */
	// shortcut: a Massif launched before the game restarted is not known, so G launches another; look for it by its process when that matters.
	private static Process massif;
	private static Boolean pauseOnLostFocus;

	final Path world;
	final ResourceKey<Level> dimension;
	final Link link;
	private final Eye eye = new Eye();
	Link.Request request;
	private Diff diff;
	private int[] limits;
	Mode mode = Mode.LIVE;
	/** The last send taken, and the highest. */
	private Link.Sent last;
	long handled;
	/** The Undo presses less the Redo ones asked of Massif for this request ({@code history.json}). */
	long back;
	/** Massif's height pack as last seen ({@code overworld.json}), and whether it is known yet. */
	private String pack;
	private boolean packKnown;
	boolean busy, rejoin;
	Component status = Component.empty();
	final ArrayDeque<WorldBridge.Written> written = new ArrayDeque<>();
	/** The preview: what the player sees, and what the world holds there. */
	final Map<Long, BlockState> preview = new HashMap<>(), under = new HashMap<>();
	private final Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> previewBiomes = new HashMap<>();
	private List<AABB> boxes = List.of();
	private long boxesUntil;
	private int boxColor;
	private int ticks;

	private Bridge(Path world, ResourceKey<Level> dimension, Path dir) {
		this.world = world;
		this.dimension = dimension;
		this.link = new Link(dir);
	}

	/** G: the link's screen, asking Massif for the land around the player the first time in a world. */
	static void open(Minecraft mc) {
		LocalPlayer player = mc.player;
		if (player == null) return;
		IntegratedServer server = mc.getSingleplayerServer();
		if (server == null) {
			player.sendOverlayMessage(Component.translatable("massif.singleplayer_only"));
			return;
		}
		Path world = worldOf(server);
		ResourceKey<Level> dimension = player.level().dimension();
		if (current == null || !current.world.equals(world) || !current.dimension.equals(dimension)) {
			current = new Bridge(world, dimension, mc.gameDirectory.toPath().resolve("massif-link"));
			current.request(mc);
		}
		mc.gui.setScreen(new BridgeScreen(current));
	}

	static Path worldOf(IntegratedServer server) {
		return server.getWorldPath(LevelResource.ROOT).toAbsolutePath().normalize();
	}

	/** Asks Massif for the chunks around the player, the world saved first so that Massif reads it as it is. */
	void request(Minecraft mc) {
		IntegratedServer server = mc.getSingleplayerServer();
		LocalPlayer player = mc.player;
		if (server == null || player == null || busy) return;
		ServerLevel level = server.getLevel(dimension);
		if (level == null) return;
		discardPreview(mc);
		ChunkPos at = player.chunkPosition();
		Link.Request r = new Link.Request(System.currentTimeMillis(), world.toString(), dimension.identifier().getPath(), new int[] {at.x() - RADIUS, at.z() - RADIUS, at.x() + RADIUS, at.z() + RADIUS}, SharedConstants.getCurrentVersion().name());
		PalettedContainerFactory factory = PalettedContainerFactory.create(server.registryAccess());
		int[] now = {level.getMinSectionY(), level.getMaxSectionY()};
		busy = true;
		status = Component.translatable("massif.status.saving");
		server.submit(() -> server.saveAllChunks(true, true, true)).whenCompleteAsync((saved, error) -> {
			busy = false;
			if (error != null) {
				fail(error);
				return;
			}
			try {
				link.write(r);
			} catch (IOException e) {
				fail(e);
				return;
			}
			request = r;
			diff = new Diff(factory, dimension, r.area(), now[0], now[1]);
			limits = now;
			last = null;
			handled = 0;
			back = 0;
			packKnown = false;
			launch(mc);
		}, mc);
	}

	/** Massif opened on the request, unless it runs already (it sees the request change). */
	void launch(Minecraft mc) {
		if (request == null) return;
		if (massif != null && massif.isAlive()) {
			status = Component.translatable("massif.status.asked");
			return;
		}
		Path exe = Link.massif(mc.gameDirectory.toPath().resolve("config"));
		if (exe == null) {
			status = Component.translatable("massif.status.no_massif");
			return;
		}
		try {
			massif = new ProcessBuilder(exe.toString(), link.requestFile().toString()).directory(exe.getParent().toFile()).redirectErrorStream(true).redirectOutput(Redirect.DISCARD).start();
			status = Component.translatable("massif.status.opening");
		} catch (IOException e) {
			fail(e);
		}
	}

	static void tickAll(Minecraft mc) {
		if (mc.level == null) {
			// At the title screen: the player's own pause setting again.
			if (pauseOnLostFocus != null) mc.options.pauseOnLostFocus = pauseOnLostFocus;
			pauseOnLostFocus = null;
			return;
		}
		if (current != null) current.tick(mc);
	}

	private void tick(Minecraft mc) {
		if (request == null) return;
		// The game keeps running beside Massif's window, so that its changes show as they are made.
		if (pauseOnLostFocus == null) {
			pauseOnLostFocus = mc.options.pauseOnLostFocus;
			mc.options.pauseOnLostFocus = false;
		}
		highlight();
		eye.draw(mc, link.view());
		IntegratedServer server = mc.getSingleplayerServer();
		if (busy || ++ticks % 5 != 0 || server == null || !worldOf(server).equals(world)) return;
		ServerLevel level = server.getLevel(dimension);
		if (level == null) return;
		int[] now = {level.getMinSectionY(), level.getMaxSectionY()};
		boolean taller = now[0] != limits[0] || now[1] != limits[1];
		if (taller) {
			// Rejoined with Massif's height: what was held back past the old limits comes now.
			limits = now;
			diff.limits(now[0], now[1]);
			if (last != null) {
				receive(mc, last);
				return;
			}
		}
		Link.Sent sent = link.sent();
		if (sent != null && sent.seq() == request.seq() && sent.n() > handled) receive(mc, sent);
	}

	private void receive(Minecraft mc, Link.Sent sent) {
		busy = true;
		last = sent;
		handled = Math.max(handled, sent.n());
		Diff d = diff;
		CompletableFuture.supplyAsync(() -> {
			try {
				long t = System.nanoTime();
				Diff.Changes changes = d.next(sent.base(), sent.sent());
				LOG.info("Massif send {}: {} blocks, biomes of {} chunks changed, found in {} ms", sent.n(), changes.blocks(), changes.biomes().size(), (System.nanoTime() - t) / 1_000_000);
				return changes;
			} catch (IOException e) {
				throw new UncheckedIOException(e);
			}
		}, DIFFS).whenCompleteAsync((changes, error) -> {
			if (error != null) {
				busy = false;
				fail(error);
				return;
			}
			height(sent);
			if (changes.isEmpty()) {
				busy = false;
			} else if (mode == Mode.PREVIEW) {
				busy = false;
				addPreview(mc, changes);
			} else {
				write(mc, changes.pos(), changes.state(), changes.biomes());
			}
		}, mc);
	}

	private void write(Minecraft mc, long[] pos, BlockState[] state, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		IntegratedServer server = mc.getSingleplayerServer();
		ServerLevel level = server == null ? null : server.getLevel(dimension);
		if (level == null) {
			busy = false;
			return;
		}
		busy = true;
		long t = System.nanoTime();
		server.submit(() -> WorldBridge.write(level, pos, state, biomes)).whenCompleteAsync((w, error) -> {
			LOG.info("Massif: {} blocks written in {} ms", w == null ? 0 : w.blocks(), (System.nanoTime() - t) / 1_000_000);
			busy = false;
			if (error != null) {
				fail(error);
				return;
			}
			if (w.blocks() > 0 || !w.biomesWere().isEmpty()) {
				written.push(w);
				if (written.size() > UNDOS) written.removeLast();
			}
			flash(w.pos(), LIVE_COLOR);
			int chunks = w.biomesWere().size();
			say(mc, chunks == 0 ? Component.translatable("massif.status.written", w.blocks()) : Component.translatable("massif.status.written_biomes", w.blocks(), chunks));
		}, mc);
	}

	/** Shown to the player only: the world keeps its blocks until Apply. */
	private void addPreview(Minecraft mc, Diff.Changes changes) {
		ClientLevel level = mc.level;
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int k = 0; k < changes.blocks(); k++) {
			long at = changes.pos()[k];
			BlockState to = changes.state()[k];
			p.set(at);
			BlockState held = under.containsKey(at) ? under.get(at) : level.getBlockState(p);
			if (held == to) {
				preview.remove(at);
				under.remove(at);
			} else {
				under.putIfAbsent(at, held);
				preview.put(at, to);
			}
			if (level.hasChunk(p.getX() >> 4, p.getZ() >> 4)) level.setBlock(p, to, WorldBridge.FLAGS);
		}
		changes.biomes().forEach((chunk, sections) -> previewBiomes.computeIfAbsent(chunk, c -> new HashMap<>()).putAll(sections));
		showPreview();
		say(mc, Component.translatable("massif.status.preview", preview.size()));
	}

	private void showPreview() {
		boxes = boxes(preview.keySet().stream().mapToLong(Long::longValue).toArray());
		boxesUntil = Long.MAX_VALUE;
		boxColor = PREVIEW_COLOR;
	}

	/** The preview written into the world, as one change to undo. */
	void applyPreview(Minecraft mc) {
		if (busy || (preview.isEmpty() && previewBiomes.isEmpty())) return;
		long[] pos = new long[preview.size()];
		BlockState[] state = new BlockState[pos.length];
		int k = 0;
		for (Map.Entry<Long, BlockState> e : preview.entrySet()) {
			pos[k] = e.getKey();
			state[k++] = e.getValue();
		}
		Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes = new HashMap<>(previewBiomes);
		preview.clear();
		under.clear();
		previewBiomes.clear();
		boxes = List.of();
		write(mc, pos, state, biomes);
	}

	/** The world shown again as it is. */
	void discardPreview(Minecraft mc) {
		ClientLevel level = mc.level;
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		if (level != null) {
			under.forEach((at, state) -> {
				p.set(at);
				if (level.hasChunk(p.getX() >> 4, p.getZ() >> 4)) level.setBlock(p, state, WorldBridge.FLAGS);
			});
		}
		preview.clear();
		under.clear();
		previewBiomes.clear();
		if (boxesUntil == Long.MAX_VALUE) boxes = List.of();
	}

	void mode(Minecraft mc, Mode to) {
		mode = to;
		if (to == Mode.LIVE) applyPreview(mc);
	}

	/** Massif is open on this request: it says where it looks. */
	boolean massifOpen() {
		return request != null && link.view() != null;
	}

	/**
	 * Takes back Massif's last change. With Massif open, in Massif, whose map then comes into the world as any change,
	 * so that both keep the same history; with Massif closed, what the last change written replaced is put back.
	 */
	void undo(Minecraft mc) {
		if (massifOpen()) {
			step(mc, 1);
			return;
		}
		IntegratedServer server = mc.getSingleplayerServer();
		ServerLevel level = server == null ? null : server.getLevel(dimension);
		if (busy || written.isEmpty() || level == null) return;
		WorldBridge.Written w = written.pop();
		busy = true;
		server.submit(() -> WorldBridge.revert(level, w)).whenCompleteAsync((done, error) -> {
			busy = false;
			if (error != null) {
				fail(error);
				return;
			}
			flash(w.pos(), 0xFFB347);
			say(mc, Component.translatable("massif.status.undone", w.blocks()));
		}, mc);
	}

	/** Makes Massif's change undone again, in Massif (open only). */
	void redo(Minecraft mc) {
		if (massifOpen()) step(mc, -1);
	}

	/** Massif's history stepped back ({@code by} 1) or forward (-1). */
	private void step(Minecraft mc, int by) {
		try {
			link.history(request.seq(), back + by);
			back += by;
			say(mc, Component.translatable(by > 0 ? "massif.status.undo_asked" : "massif.status.redo_asked"));
		} catch (IOException e) {
			fail(e);
		}
	}

	/** Massif's world height, when it changed: its data pack put into the world, which takes it once rejoined. */
	private void height(Link.Sent sent) {
		if (!dimension.equals(Level.OVERWORLD)) return;
		try {
			if (!packKnown) {
				pack = packOf(sent.base());
				packKnown = true;
			}
			String now = packOf(sent.sent());
			if (java.util.Objects.equals(now, pack)) return;
			pack = now;
			Path to = world.resolve("datapacks").resolve("massif_build_limits");
			if (now == null) Link.delete(to);
			else Link.copy(sent.sent().resolve("datapacks").resolve("massif_build_limits"), to);
			rejoin = true;
			status = Component.translatable("massif.status.height");
		} catch (IOException e) {
			fail(e);
		}
	}

	private static String packOf(Path export) throws IOException {
		Path f = export.resolve("datapacks/massif_build_limits/data/minecraft/dimension_type/overworld.json");
		return Files.isRegularFile(f) ? Files.readString(f) : null;
	}

	/** Leaves the world and opens it again, so that it takes Massif's height. */
	void rejoin(Minecraft mc) {
		rejoin = false;
		mc.disconnectWithSavingScreen();
		mc.createWorldOpenFlows().openWorld(world.getFileName().toString(), () -> mc.gui.setScreen(new TitleScreen()));
	}

	/** Boxes around what changed: a column each, or a chunk each when there are too many columns. */
	static List<AABB> boxes(long[] pos) {
		Map<Long, int[]> columns = new HashMap<>();
		for (long p : pos) span(columns, ((long) BlockPos.getX(p) << 32) | (BlockPos.getZ(p) & 0xFFFFFFFFL), BlockPos.getY(p));
		boolean chunks = columns.size() > COLUMNS;
		if (chunks) {
			Map<Long, int[]> byChunk = new HashMap<>();
			columns.forEach((column, ys) -> {
				long c = column, key = ChunkPos.pack((int) (c >> 32) >> 4, (int) c >> 4);
				span(byChunk, key, ys[0]);
				span(byChunk, key, ys[1]);
			});
			columns = byChunk;
		}
		List<AABB> out = new ArrayList<>(columns.size());
		int size = chunks ? 16 : 1;
		columns.forEach((key, ys) -> {
			long c = key;
			int x = chunks ? ChunkPos.getX(c) * 16 : (int) (c >> 32), z = chunks ? ChunkPos.getZ(c) * 16 : (int) c;
			out.add(new AABB(x, ys[0], z, x + size, ys[1] + 1, z + size));
		});
		return out;
	}

	private static void span(Map<Long, int[]> m, long key, int y) {
		int[] ys = m.computeIfAbsent(key, k -> new int[] {y, y});
		ys[0] = Math.min(ys[0], y);
		ys[1] = Math.max(ys[1], y);
	}

	private void flash(long[] pos, int color) {
		if (!preview.isEmpty()) return;
		boxes = boxes(pos);
		boxesUntil = System.currentTimeMillis() + FLASH;
		boxColor = color;
	}

	/** The boxes drawn each tick, fading once a change is written. */
	private void highlight() {
		if (boxes.isEmpty()) return;
		long now = System.currentTimeMillis();
		if (now > boxesUntil) {
			boxes = List.of();
			return;
		}
		float a = boxesUntil == Long.MAX_VALUE ? 1 : (boxesUntil - now) / (float) FLASH;
		GizmoStyle style = GizmoStyle.strokeAndFill((Math.round(a * 0xE0) << 24) | boxColor, 2, (Math.round(a * 0x50) << 24) | boxColor);
		for (AABB b : boxes) Gizmos.cuboid(b, style);
	}

	private void say(Minecraft mc, Component text) {
		status = text;
		if (mc.player != null && mc.gui.screen() == null) mc.player.sendOverlayMessage(text);
	}

	private void fail(Throwable error) {
		Throwable cause = error.getCause() != null ? error.getCause() : error;
		LOG.error("Massif link", cause);
		status = Component.translatable("massif.status.failed", String.valueOf(cause.getMessage()));
	}
}
