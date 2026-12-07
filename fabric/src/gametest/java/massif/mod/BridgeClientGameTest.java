package massif.mod;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;
import net.fabricmc.fabric.api.client.gametest.v1.FabricClientGameTest;
import net.fabricmc.fabric.api.client.gametest.v1.context.ClientGameTestContext;
import net.fabricmc.fabric.api.client.gametest.v1.context.TestSingleplayerContext;
import net.fabricmc.fabric.api.client.gametest.v1.world.TestWorldSave;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.QuartPos;
import net.minecraft.core.SectionPos;
import net.minecraft.core.registries.Registries;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.biome.Biomes;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.PalettedContainerRO;
import net.minecraft.world.level.chunk.storage.RegionFileStorage;
import net.minecraft.world.level.chunk.storage.RegionStorageInfo;
import net.minecraft.world.level.chunk.storage.SerializableChunkData;
import net.minecraft.world.level.dimension.DimensionType;
import net.minecraft.world.level.levelgen.Heightmap;

/**
 * The link with Massif end to end in a real client, Massif's sends written by the game itself as Massif writes
 * them (whole region files of the land around the player). G asks for the land; a tower of gold and a desert
 * come in Live and are written into the world, undone, then a pillar of diamond comes in Preview, seen by the
 * player only, then applied. Screenshots of each step go to the run folder.
 */
public class BridgeClientGameTest implements FabricClientGameTest {
	@Override
	public void runTest(ClientGameTestContext ctx) {
		TestWorldSave save;
		final BlockPos foot;
		try (TestSingleplayerContext sp = ctx.worldBuilder().create()) {
			sp.getConnection().waitForChunksRender();
			ctx.getInput().pressKey(MassifClient.GOD_VIEW);
			ctx.waitForScreen(BridgeScreen.class);
			ctx.waitFor(mc -> Bridge.current != null && Bridge.current.request != null, 1200);
			ctx.takeScreenshot("massif-1-link");
			Link.Request request = ctx.computeOnClient(mc -> Bridge.current.request);
			Path dir = ctx.computeOnClient(mc -> Bridge.current.link.dir);
			BlockPos near = ctx.computeOnClient(mc -> mc.player.blockPosition().offset(6, 0, 6));
			Path base = dir.resolve("base-" + request.seq()), sent1 = dir.resolve("sent-" + request.seq() + "-1"), sent2 = dir.resolve("sent-" + request.seq() + "-2");

			// Massif's first send: the land with a tower of gold and its section a desert.
			foot = sp.getServer().computeOnServer(server -> {
				ServerLevel level = server.overworld();
				BlockPos at = level.getHeightmapPos(Heightmap.Types.WORLD_SURFACE, near);
				export(level, base, at);
				Holder<Biome> desert = server.registryAccess().lookupOrThrow(Registries.BIOME).getOrThrow(Biomes.DESERT);
				LevelChunk chunk = level.getChunkAt(at);
				int sy = SectionPos.blockToSectionCoord(at.getY());
				PalettedContainerRO<Holder<Biome>> was = WorldBridge.biomesOf(level, at);
				for (int y = 0; y < 5; y++) level.setBlock(at.above(y), Blocks.GOLD_BLOCK.defaultBlockState(), WorldBridge.FLAGS);
				chunk.fillBiomesFromNoise((x, y, z) -> QuartPos.toSection(y) == sy ? desert : chunk.getNoiseBiome(x, y, z));
				export(level, sent1, at);
				// The world as it was: only the link writes the tower.
				for (int y = 0; y < 5; y++) level.setBlock(at.above(y), Blocks.AIR.defaultBlockState(), WorldBridge.FLAGS);
				WorldBridge.biomes(level, Map.of(ChunkPos.pack(at), Map.of(sy, was)));
				return at;
			});
			tell(dir, request.seq(), 1, base, sent1);
			ctx.waitFor(mc -> !Bridge.current.busy && !Bridge.current.written.isEmpty(), 1200);
			sp.getServer().runOnServer(server -> {
				ServerLevel level = server.overworld();
				for (int y = 0; y < 5; y++) if (!level.getBlockState(foot.above(y)).is(Blocks.GOLD_BLOCK)) throw new AssertionError("no gold at " + foot.above(y) + ": " + level.getBlockState(foot.above(y)));
				if (!level.getBiome(foot).is(Biomes.DESERT)) throw new AssertionError("the biome is " + level.getBiome(foot) + ", not the desert");
			});
			int written = ctx.computeOnClient(mc -> Bridge.current.written.peek().blocks());
			if (written != 5) throw new AssertionError(written + " blocks written, not the tower's 5");
			ctx.runOnClient(mc -> mc.gui.setScreen(null));
			ctx.getInput().lookAt(foot.above(2));
			ctx.waitTicks(4);
			ctx.takeScreenshot("massif-2-live");

			// Massif open (it says where it looks): Undo and Redo step its history, and the world waits for its send.
			Path view = dir.resolve("view.json");
			write(view, "{\"eye\": [0, 100, 0], \"target\": [0, 64, 0], \"area\": null}");
			ctx.runOnClient(mc -> Bridge.current.undo(mc));
			ctx.runOnClient(mc -> Bridge.current.undo(mc));
			ctx.runOnClient(mc -> Bridge.current.redo(mc));
			String asked = read(dir.resolve("history.json")).replaceAll("\\s", "");
			if (!asked.equals("{\"seq\":" + request.seq() + ",\"back\":1}")) throw new AssertionError("Massif was asked " + asked);
			sp.getServer().runOnServer(server -> {
				if (!server.overworld().getBlockState(foot).is(Blocks.GOLD_BLOCK)) throw new AssertionError("an undo for Massif changed the world itself");
			});
			// Massif closed: the last change written is put back by the game.
			write(view, "");
			ctx.runOnClient(mc -> Bridge.current.undo(mc));
			ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.written.isEmpty(), 1200);
			sp.getServer().runOnServer(server -> {
				ServerLevel level = server.overworld();
				if (!level.getBlockState(foot).isAir()) throw new AssertionError("undo left " + level.getBlockState(foot));
				if (level.getBiome(foot).is(Biomes.DESERT)) throw new AssertionError("undo left the desert");
			});

			// Massif's second send, in Preview: the tower gone again, a pillar of diamond beside it.
			ctx.runOnClient(mc -> Bridge.current.mode(mc, Bridge.Mode.PREVIEW));
			BlockPos pillar = foot.east(3);
			sp.getServer().runOnServer(server -> {
				ServerLevel level = server.overworld();
				for (int y = 0; y < 3; y++) level.setBlock(pillar.above(y), Blocks.DIAMOND_BLOCK.defaultBlockState(), WorldBridge.FLAGS);
				export(level, sent2, foot);
				for (int y = 0; y < 3; y++) level.setBlock(pillar.above(y), Blocks.AIR.defaultBlockState(), WorldBridge.FLAGS);
			});
			tell(dir, request.seq(), 2, base, sent2);
			ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.preview.size() == 3, 1200);
			ctx.waitTicks(4);
			if (!ctx.computeOnClient(mc -> mc.level.getBlockState(pillar).is(Blocks.DIAMOND_BLOCK))) throw new AssertionError("the player does not see the preview");
			sp.getServer().runOnServer(server -> {
				if (!server.overworld().getBlockState(pillar).isAir()) throw new AssertionError("the preview reached the world");
			});
			ctx.getInput().lookAt(pillar.above());
			ctx.waitTicks(4);
			ctx.takeScreenshot("massif-3-preview");

			ctx.runOnClient(mc -> Bridge.current.applyPreview(mc));
			ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.preview.isEmpty() && !Bridge.current.written.isEmpty(), 1200);
			sp.getServer().runOnServer(server -> {
				ServerLevel level = server.overworld();
				for (int y = 0; y < 3; y++) if (!level.getBlockState(pillar.above(y)).is(Blocks.DIAMOND_BLOCK)) throw new AssertionError("apply left " + level.getBlockState(pillar.above(y)));
			});
			ctx.waitTicks(4);
			ctx.takeScreenshot("massif-4-applied");
			// The preview took the tower's section back from the desert: its undo holds biomes.
			if (ctx.computeOnClient(mc -> Bridge.current.written.peek().biomesWere().isEmpty())) throw new AssertionError("the applied preview kept no biomes to undo");

			String cli = System.getenv("MASSIF_CLI");
			if (cli != null) realMassif(ctx, sp, cli, System.getenv("MASSIF_JAR"));
			save = sp.getWorldSave();
		}

		// The world left and rejoined: the undo kept from before holds the old server's biomes, which the new one must send by its own ids.
		try (TestSingleplayerContext sp = save.open()) {
			sp.getConnection().waitForChunksRender();
			ctx.runOnClient(mc -> Bridge.current.undo(mc));
			ctx.waitFor(mc -> !Bridge.current.busy, 1200);
			ctx.waitTicks(4);
			if (!ctx.computeOnClient(mc -> mc.level != null && mc.getConnection() != null)) throw new AssertionError("the undo after rejoining disconnected the player");
			sp.getServer().runOnServer(server -> {
				Biome there = server.overworld().getBiome(foot).value();
				if (server.registryAccess().lookupOrThrow(Registries.BIOME).getId(there) < 0) throw new AssertionError("the undo after rejoining put back a biome of the server before");
			});
		}
	}

	/**
	 * Massif's own exports (its command line, as the app writes them): the area around the player imported, exported
	 * twice as it is (nothing must come of the second), then with a desert pyramid Massif places, which comes into
	 * the world block for block.
	 */
	private static void realMassif(ClientGameTestContext ctx, TestSingleplayerContext sp, String cli, String jar) {
		ctx.runOnClient(mc -> Bridge.current.mode(mc, Bridge.Mode.LIVE));
		long before = ctx.computeOnClient(mc -> Bridge.current.request.seq());
		ctx.runOnClient(mc -> Bridge.current.request(mc));
		ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.request.seq() != before, 1200);
		Link.Request request = ctx.computeOnClient(mc -> Bridge.current.request);
		Path dir = ctx.computeOnClient(mc -> Bridge.current.link.dir), map = dir.resolve("test.massif"), built = dir.resolve("test-built.massif");
		Path base = dir.resolve("base-" + request.seq()), same = dir.resolve("sent-" + request.seq() + "-1"), pyramid = dir.resolve("sent-" + request.seq() + "-2");
		BlockPos at = ctx.computeOnClient(mc -> mc.player.blockPosition().offset(24, 0, 0));
		int[] a = request.area();
		run(cli, "import-minecraft", request.world(), map.toString(), "--above", "keep", "--caves", "--area", a[0] + "," + a[1] + "," + a[2] + "," + a[3]);
		run(cli, "export", map.toString(), base.toString(), "--version", request.version(), "--overwrite");
		run(cli, "export", map.toString(), same.toString(), "--version", request.version(), "--overwrite");
		int written = ctx.computeOnClient(mc -> Bridge.current.written.size());
		tell(dir, request.seq(), 1, base, same);
		ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.handled == 1, 2400);
		ctx.waitTicks(2);
		String status = ctx.computeOnClient(mc -> Bridge.current.status.getString());
		if (status.startsWith("Failed")) throw new AssertionError(status);
		if (ctx.computeOnClient(mc -> Bridge.current.written.size()) != written) throw new AssertionError("Massif's map exported as it was changed the world: " + status);
		if (jar == null) return;
		run(cli, "structure", map.toString(), built.toString(), "desert_pyramid", String.valueOf(at.getX()), String.valueOf(at.getZ()), "--jar", jar);
		run(cli, "export", built.toString(), pyramid.toString(), "--version", request.version(), "--overwrite");
		tell(dir, request.seq(), 2, base, pyramid);
		ctx.waitFor(mc -> !Bridge.current.busy && Bridge.current.handled == 2, 2400);
		ctx.waitTicks(2);
		int blocks = ctx.computeOnClient(mc -> Bridge.current.written.size() > written ? Bridge.current.written.peek().blocks() : 0);
		if (blocks < 500) throw new AssertionError("Massif's pyramid wrote " + blocks + " blocks: " + ctx.computeOnClient(mc -> Bridge.current.status.getString()));
		ctx.getInput().lookAt(at.above(8));
		sp.getConnection().waitForChunksRender();
		ctx.takeScreenshot("massif-5-real-massif");
	}

	private static void run(String... command) {
		try {
			Process p = new ProcessBuilder(command).redirectErrorStream(true).start();
			String out = new String(p.getInputStream().readAllBytes());
			if (p.waitFor() != 0) throw new AssertionError(String.join(" ", command) + " failed:\n" + out);
		} catch (IOException e) {
			throw new java.io.UncheckedIOException(e);
		} catch (InterruptedException e) {
			throw new AssertionError(e);
		}
	}

	/** The 3 × 3 chunks around {@code at}, written as Massif exports them: region files of a world folder. */
	private static void export(ServerLevel level, Path world, BlockPos at) {
		try {
			write(level, DimensionType.getStorageFolder(Level.OVERWORLD, world).resolve("region"), ChunkPos.containing(at));
		} catch (IOException e) {
			throw new java.io.UncheckedIOException(e);
		}
	}

	private static void write(ServerLevel level, Path region, ChunkPos c) throws IOException {
		Files.createDirectories(region);
		try (RegionFileStorage storage = new RegionFileStorage(new RegionStorageInfo("test", Level.OVERWORLD, "chunk"), region, true)) {
			for (int dz = -1; dz <= 1; dz++) {
				for (int dx = -1; dx <= 1; dx++) {
					LevelChunk chunk = level.getChunk(c.x() + dx, c.z() + dz);
					storage.write(chunk.getPos(), SerializableChunkData.copyOf(level, chunk).write());
				}
			}
		}
	}

	private static void tell(Path dir, long seq, long n, Path base, Path sent) {
		try {
			Link.writeWhole(dir.resolve("sent.json"), "{\"seq\": %d, \"n\": %d, \"base\": %s, \"sent\": %s}".formatted(seq, n, quote(base), quote(sent)));
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}

	private static void write(Path file, String text) {
		try {
			if (text.isEmpty()) Files.deleteIfExists(file);
			else Link.writeWhole(file, text);
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}

	private static String read(Path file) {
		try {
			return Files.readString(file);
		} catch (IOException e) {
			throw new AssertionError(e);
		}
	}

	private static String quote(Path p) {
		return '"' + p.toString().replace("\\", "\\\\") + '"';
	}
}
