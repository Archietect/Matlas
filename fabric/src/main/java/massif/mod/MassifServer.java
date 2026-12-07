package massif.mod;

import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;
import net.fabricmc.api.ModInitializer;
import net.fabricmc.fabric.api.event.lifecycle.v1.ServerLifecycleEvents;
import net.fabricmc.fabric.api.networking.v1.ServerPlayConnectionEvents;
import net.fabricmc.fabric.api.networking.v1.ServerPlayNetworking;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.registries.Registries;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.Tag;
import net.minecraft.network.chat.Component;
import net.minecraft.network.chat.ComponentSerialization;
import net.minecraft.resources.Identifier;
import net.minecraft.resources.ResourceKey;
import net.minecraft.server.MinecraftServer;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.server.level.ServerPlayer;
import net.minecraft.server.permissions.Permissions;
import net.minecraft.server.players.NameAndId;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.PalettedContainerFactory;
import net.minecraft.world.level.chunk.PalettedContainerRO;
import net.minecraft.world.level.chunk.storage.SerializableChunkData;
import net.minecraft.world.level.storage.LevelResource;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;

/**
 * The link's server side, on a dedicated server as in singleplayer: who may link with Massif, the land around a
 * player sent to their game for Massif to open, the changes made in Massif written into the world, outlined for
 * everyone in the player's colour and logged by player and time, and undone or redone, by the player for their own
 * changes and by the admins (operators, the singleplayer host) for anyone's. What it keeps is in {@link Journal}.
 *
 * <p>What the game asks ({@code op}): {@code area} (the land around the player), {@code more} (its next chunks),
 * {@code write} (a change, in parts), {@code undo} and {@code redo} (an entry of the log, or the player's last),
 * {@code admin} (the players and the log) and {@code permit} (an admin's choice). What it answers: {@code chunks},
 * {@code state} (the player's standing, and what just happened), {@code flash} (what changed, outlined) and
 * {@code admin}.
 */
public final class MassifServer implements ModInitializer {
	private static final Logger LOG = LoggerFactory.getLogger("massif");
	/** Chunks sent each side of the player's: 33 × 33 chunks, 528 blocks a side. */
	static final int RADIUS = 16;
	/** Chunks sent per message: the game asks for the next ones as each comes in. */
	private static final int BATCH = 32;
	static Journal journal;
	/** Each player's link. Kept while the game runs, so that a singleplayer world rejoined for a new height keeps it. */
	private static final Map<UUID, Session> sessions = new HashMap<>();

	/** The land sent to a player's Massif, how much of it is sent, and a change coming in parts. */
	private static final class Session {
		final Path world;
		final long seq;
		final ResourceKey<Level> dimension;
		final int[] area;
		int sent;
		final List<WorldBridge.Written> parts = new ArrayList<>();

		Session(Path world, long seq, ResourceKey<Level> dimension, int[] area) {
			this.world = world;
			this.seq = seq;
			this.dimension = dimension;
			this.area = area;
		}
	}

	@Override
	public void onInitialize() {
		Net.register();
		ServerLifecycleEvents.SERVER_STARTED.register(server -> journal = Journal.load(server.getWorldPath(LevelResource.ROOT).resolve("massif")));
		ServerLifecycleEvents.SERVER_STOPPED.register(server -> {
			journal = null;
			Journal.flush();
		});
		ServerPlayConnectionEvents.JOIN.register((handler, sender, server) -> state(handler.player, null));
		ServerPlayConnectionEvents.DISCONNECT.register((handler, server) -> commit(handler.player));
		ServerPlayNetworking.registerGlobalReceiver(Net.ToServer.TYPE, (m, ctx) -> receive(ctx.player(), m.body()));
	}

	static boolean admin(MinecraftServer server, NameAndId player) {
		return server.getProfilePermissions(player).hasPermission(Permissions.COMMANDS_GAMEMASTER) || server.isSingleplayerOwner(player);
	}

	static void receive(ServerPlayer p, CompoundTag m) {
		if (journal == null) return;
		MinecraftServer server = p.level().getServer();
		boolean admin = admin(server, p.nameAndId());
		String op = m.getStringOr("op", "");
		switch (op) {
			case "area" -> area(p, admin);
			case "more" -> more(p, m.getLongOr("seq", 0));
			case "write" -> write(p, m, admin);
			case "undo", "redo" -> undo(p, m.getIntOr("id", -1), op.equals("redo"), admin);
			case "admin" -> {
				if (admin) Net.send(p, adminData(server));
			}
			case "permit" -> {
				if (admin) permit(server, p, m);
			}
			default -> LOG.warn("Massif: {} sent {}, unknown", p.getPlainTextName(), op);
		}
	}

	/** What the player's game shows: whether they may link, are an admin, their colour, what they can undo and redo, and what just happened. */
	static void state(ServerPlayer p, Component said) {
		if (journal == null || !ServerPlayNetworking.canSend(p, Net.ToClient.TYPE)) return;
		boolean admin = admin(p.level().getServer(), p.nameAndId());
		int[] undos = journal.undos(p.getUUID());
		CompoundTag m = Net.op("state");
		m.putBoolean("allowed", journal.allowed(p.getUUID(), admin));
		m.putBoolean("admin", admin);
		m.putInt("color", journal.member(p.getUUID(), p.getPlainTextName()).color);
		m.putInt("undos", undos[0]);
		m.putInt("redos", undos[1]);
		if (said != null) m.put("said", ComponentSerialization.CODEC.encodeStart(NbtOps.INSTANCE, said).getOrThrow());
		Net.send(p, m);
	}

	/** The land around the player, for their Massif: sent in batches, the first at once. */
	private static void area(ServerPlayer p, boolean admin) {
		if (!journal.allowed(p.getUUID(), admin)) {
			state(p, Component.translatable("massif.status.denied"));
			return;
		}
		commit(p);
		ChunkPos at = p.chunkPosition();
		Session s = new Session(p.level().getServer().getWorldPath(LevelResource.ROOT), System.currentTimeMillis(), p.level().dimension(), new int[] {at.x() - RADIUS, at.z() - RADIUS, at.x() + RADIUS, at.z() + RADIUS});
		sessions.put(p.getUUID(), s);
		state(p, null);
		more(p, s.seq);
	}

	/** The player's link in this world: one left from another world opened in the same game is not theirs here. */
	private static Session session(ServerPlayer p) {
		Session s = sessions.get(p.getUUID());
		return s != null && s.world.equals(p.level().getServer().getWorldPath(LevelResource.ROOT)) ? s : null;
	}

	/** The next chunks of the land asked for, as the world has them: loaded ones as they are now, the others as saved. */
	private static void more(ServerPlayer p, long seq) {
		Session s = session(p);
		ServerLevel level = s == null || s.seq != seq ? null : p.level().getServer().getLevel(s.dimension);
		if (level == null) return;
		int w = s.area[2] - s.area[0] + 1, total = w * (s.area[3] - s.area[1] + 1);
		List<CompletableFuture<Optional<CompoundTag>>> chunks = new ArrayList<>();
		List<ChunkPos> where = new ArrayList<>();
		for (; s.sent < total && chunks.size() < BATCH; s.sent++) {
			ChunkPos pos = new ChunkPos(s.area[0] + s.sent % w, s.area[1] + s.sent / w);
			LevelChunk chunk = level.getChunkSource().getChunkNow(pos.x(), pos.z());
			// One read from disk may be the copy waiting to be written: changed only once copied.
			chunks.add(chunk != null ? CompletableFuture.completedFuture(Optional.of(SerializableChunkData.copyOf(level, chunk).write())) : level.getChunkSource().chunkMap.read(pos).thenApply(t -> t.map(CompoundTag::copy)));
			where.add(pos);
		}
		int sent = s.sent;
		CompletableFuture.allOf(chunks.toArray(CompletableFuture[]::new)).handleAsync((v, error) -> {
			if (error != null) LOG.warn("Massif: chunks for {} could not be read", p.getPlainTextName(), error);
			ListTag list = new ListTag();
			long[] at = new long[chunks.size()];
			for (int k = 0; k < chunks.size(); k++) {
				CompletableFuture<Optional<CompoundTag>> c = chunks.get(k);
				if (c.isCompletedExceptionally() || c.join().isEmpty()) continue;
				at[list.size()] = where.get(k).pack();
				list.add(withoutLight(c.join().get()));
			}
			CompoundTag m = Net.op("chunks");
			m.putLongArray("at", Arrays.copyOf(at, list.size()));
			m.putLong("seq", s.seq);
			m.putString("dimension", s.dimension.identifier().toString());
			m.putIntArray("area", s.area);
			m.putInt("sent", sent);
			m.putInt("total", total);
			m.put("chunks", list);
			Net.send(p, m);
			return null;
		}, level.getServer());
	}

	/** Light is the game's to work out: the land weighs half as much without it. */
	private static CompoundTag withoutLight(CompoundTag chunk) {
		for (Tag s : chunk.getListOrEmpty(SerializableChunkData.SECTIONS_TAG)) {
			if (!(s instanceof CompoundTag c)) continue;
			c.remove(SerializableChunkData.BLOCK_LIGHT_TAG);
			c.remove(SerializableChunkData.SKY_LIGHT_TAG);
		}
		return chunk;
	}

	/**
	 * A change made in the player's Massif, or a part of it: written only where their Massif may change the world (the
	 * land it was sent, within the world's height), outlined for everyone there, and logged once its last part is in.
	 */
	private static void write(ServerPlayer p, CompoundTag m, boolean admin) {
		Session s = session(p);
		MinecraftServer server = p.level().getServer();
		if (s == null || s.seq != m.getLongOr("seq", 0)) {
			// The server restarted since the land was sent: nothing to check the change against.
			state(p, Component.translatable("massif.status.expired"));
			return;
		}
		ServerLevel level = server.getLevel(s.dimension);
		if (m.getBooleanOr("first", true)) commit(p);
		if (level == null || !journal.allowed(p.getUUID(), admin)) {
			state(p, Component.translatable("massif.status.denied"));
			return;
		}
		long[] pos = m.getLongArray("pos").orElse(new long[0]);
		int[] ids = m.getIntArray("states").orElse(new int[0]);
		int n = Math.min(pos.length, ids.length), kept = 0;
		long[] at = new long[n];
		BlockState[] to = new BlockState[n];
		BlockPos.MutableBlockPos b = new BlockPos.MutableBlockPos();
		for (int k = 0; k < n; k++) {
			BlockState state = Block.BLOCK_STATE_REGISTRY.byId(ids[k]);
			b.set(pos[k]);
			if (state == null || !inside(s.area, b.getX() >> 4, b.getZ() >> 4) || level.isOutsideBuildHeight(b)) continue;
			at[kept] = pos[k];
			to[kept++] = state;
		}
		if (kept < n) LOG.warn("Massif: {} of {}'s {} blocks were left out: outside the land sent, or unknown", n - kept, p.getPlainTextName(), n);
		PalettedContainerFactory factory = PalettedContainerFactory.create(server.registryAccess());
		Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes = new HashMap<>();
		for (Tag t : m.getListOrEmpty("biomes")) {
			if (!(t instanceof CompoundTag c) || c.get("biomes") == null) continue;
			long chunk = c.getLongOr("chunk", 0);
			if (!inside(s.area, ChunkPos.getX(chunk), ChunkPos.getZ(chunk))) continue;
			factory.biomeContainerCodec().parse(NbtOps.INSTANCE, c.get("biomes")).result().ifPresent(section -> biomes.computeIfAbsent(chunk, k -> new HashMap<>()).put(c.getIntOr("y", 0), section));
		}
		WorldBridge.Written w = WorldBridge.write(level, Arrays.copyOf(at, kept), Arrays.copyOf(to, kept), biomes);
		s.parts.add(w);
		flash(level, w.pos(), journal.member(p.getUUID(), p.getPlainTextName()).color);
		if (m.getBooleanOr("more", false)) return;
		Journal.Entry e = commit(p);
		if (e != null) state(p, e.chunks == 0 ? Component.translatable("massif.status.written", e.blocks) : Component.translatable("massif.status.written_biomes", e.blocks, e.chunks));
	}

	private static boolean inside(int[] area, int cx, int cz) {
		return cx >= area[0] && cz >= area[1] && cx <= area[2] && cz <= area[3];
	}

	/** The parts of a player's change written so far, logged as one change; null if nothing changed. */
	private static Journal.Entry commit(ServerPlayer p) {
		Session s = session(p);
		if (journal == null || s == null || s.parts.isEmpty()) return null;
		WorldBridge.Written w = WorldBridge.Written.concat(s.parts);
		s.parts.clear();
		if (w.blocks() == 0 && w.biomesWere().isEmpty()) return null;
		MinecraftServer server = p.level().getServer();
		Journal.Entry e = journal.add(p.getUUID(), p.getPlainTextName(), s.dimension.identifier().toString(), w, PalettedContainerFactory.create(server.registryAccess()));
		LOG.info("Massif: change {} by {}: {} blocks, the biomes of {} chunks", e.id, e.name, e.blocks, e.chunks);
		return e;
	}

	/**
	 * A change of the log put back (undo) or written again (redo), by its player or an admin. A block comes back only
	 * where the world still holds what the change wrote (for a redo, what it replaced): what others changed since stays.
	 */
	private static void undo(ServerPlayer p, int id, boolean redo, boolean admin) {
		commit(p);
		Journal.Entry e = id < 0 ? journal.last(p.getUUID(), redo) : journal.entry(id);
		if (e == null || e.undone != redo || !(admin || e.player.equals(p.getUUID()) && journal.allowed(p.getUUID(), false))) return;
		MinecraftServer server = p.level().getServer();
		ServerLevel level = server.getLevel(ResourceKey.create(Registries.DIMENSION, Identifier.parse(e.dimension)));
		if (level == null) return;
		// Marked at once, so that a second press does not take it twice.
		e.undone = !redo;
		Journal j = journal;
		j.save();
		j.read(e, level.registryAccess().lookupOrThrow(Registries.BLOCK), PalettedContainerFactory.create(server.registryAccess())).whenCompleteAsync((w, error) -> {
			if (error != null) {
				e.undone = redo;
				j.save();
				LOG.error("Massif: change {} could not be read back", e.id, error);
				state(p, Component.translatable("massif.status.failed", String.valueOf(error.getMessage())));
				return;
			}
			int n = redo ? WorldBridge.swap(level, w.pos(), w.was(), w.now(), w.biomesNow()) : WorldBridge.swap(level, w.pos(), w.now(), w.was(), w.biomesWere());
			Journal.Member owner = j.members.get(e.player);
			flash(level, w.pos(), owner != null ? owner.color : 0xFFFFFF);
			LOG.info("Massif: {} {} change {} by {}: {} of its {} blocks", p.getPlainTextName(), redo ? "redid" : "undid", e.id, e.name, n, w.blocks());
			state(p, Component.translatable(redo ? "massif.status.redone" : "massif.status.undone", n));
			ServerPlayer player = server.getPlayerList().getPlayer(e.player);
			if (player != null && player != p) state(player, null);
			if (admin) Net.send(p, adminData(server));
		}, server);
	}

	/** An admin's choice: whether a player may link with Massif (1 allowed, 0 denied, -1 as the default), or the default itself. */
	private static void permit(MinecraftServer server, ServerPlayer admin, CompoundTag m) {
		int allowed = m.getIntOr("allowed", -1);
		String player = m.getStringOr("player", ""), who = "players not decided for";
		if (player.isEmpty()) {
			journal.allowByDefault = allowed == 1;
		} else {
			Journal.Member member;
			try {
				member = journal.members.get(UUID.fromString(player));
			} catch (IllegalArgumentException e) {
				return;
			}
			if (member == null) return;
			member.allowed = allowed < 0 ? null : allowed == 1;
			who = member.name;
		}
		journal.save();
		LOG.info("Massif: {} set {} to {}", admin.getPlainTextName(), who, allowed < 0 ? "the default" : allowed == 1 ? "allowed" : "denied");
		for (ServerPlayer q : server.getPlayerList().getPlayers()) state(q, null);
		Net.send(admin, adminData(server));
	}

	/** For the admins' screen: the players who linked with Massif, and the log. */
	private static CompoundTag adminData(MinecraftServer server) {
		CompoundTag m = Net.op("admin");
		m.putBoolean("allowByDefault", journal.allowByDefault);
		ListTag players = new ListTag();
		journal.members.forEach((id, member) -> {
			CompoundTag t = new CompoundTag();
			t.putString("id", id.toString());
			t.putString("name", member.name);
			t.putInt("color", member.color);
			t.putInt("allowed", member.allowed == null ? -1 : member.allowed ? 1 : 0);
			t.putBoolean("admin", admin(server, new NameAndId(id, member.name)));
			players.add(t);
		});
		ListTag log = new ListTag();
		for (Journal.Entry e : journal.log) {
			CompoundTag t = new CompoundTag();
			t.putInt("id", e.id);
			t.putLong("time", e.time);
			t.putString("player", e.player.toString());
			t.putString("name", e.name);
			t.putString("dimension", e.dimension);
			t.putInt("blocks", e.blocks);
			t.putInt("chunks", e.chunks);
			t.putBoolean("undone", e.undone);
			log.add(t);
		}
		m.put("players", players);
		m.put("log", log);
		return m;
	}

	/** Everyone in the level sees what changed outlined, in the colour of the player whose change it is. */
	private static void flash(ServerLevel level, long[] pos, int color) {
		if (pos.length == 0) return;
		CompoundTag m = Net.op("flash");
		m.putInt("color", color);
		m.putIntArray("boxes", WorldBridge.boxes(pos));
		for (ServerPlayer q : level.players()) Net.send(q, m);
	}
}
