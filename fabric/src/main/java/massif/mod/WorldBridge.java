package massif.mod;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.core.QuartPos;
import net.minecraft.core.Registry;
import net.minecraft.core.registries.Registries;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.Block;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.ChunkAccess;
import net.minecraft.world.level.chunk.LevelChunk;
import net.minecraft.world.level.chunk.LevelChunkSection;
import net.minecraft.world.level.chunk.PalettedContainerRO;

/** Massif's changes written into the world, and put back. Every method runs on the server thread. */
public final class WorldBridge {
	/**
	 * Blocks written as terrain, without the side effects of a player placing them: no water flowing into
	 * ground lowered beside it, no sand falling, no shape updates of the neighbours, no container spilling its
	 * items. The world takes the blocks exactly as Massif has them.
	 */
	static final int FLAGS = Block.UPDATE_CLIENTS | Block.UPDATE_SKIP_ALL_SIDEEFFECTS;
	private static final int COLUMNS = 4096;

	private WorldBridge() {}

	/** What a write replaced and what it wrote, to undo and redo it: blocks, and the biomes of the sections it changed. */
	public record Written(long[] pos, BlockState[] was, BlockState[] now, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomesWere, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomesNow) {
		public int blocks() {
			return pos.length;
		}

		/** A change written in parts, as one: the parts hold different blocks, and the biomes come with the last. */
		static Written concat(List<Written> parts) {
			if (parts.size() == 1) return parts.getFirst();
			long[] pos = parts.stream().flatMapToLong(w -> Arrays.stream(w.pos)).toArray();
			BlockState[] was = parts.stream().flatMap(w -> Arrays.stream(w.was)).toArray(BlockState[]::new), now = parts.stream().flatMap(w -> Arrays.stream(w.now)).toArray(BlockState[]::new);
			Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomesWere = new HashMap<>(), biomesNow = new HashMap<>();
			for (Written w : parts) {
				biomesWere.putAll(w.biomesWere);
				biomesNow.putAll(w.biomesNow);
			}
			return new Written(pos, was, now, biomesWere, biomesNow);
		}
	}

	// shortcut: a block with a block entity (a chest, a sign) is written empty, as Massif's export data for it is not read; read the chunk's block_entities when Massif places them.
	public static Written write(ServerLevel level, long[] pos, BlockState[] state, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		List<Long> at = new ArrayList<>();
		List<BlockState> was = new ArrayList<>(), now = new ArrayList<>();
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int k = 0; k < pos.length; k++) {
			p.set(pos[k]);
			BlockState old = level.getBlockState(p);
			if (old == state[k] || level.isOutsideBuildHeight(p)) continue;
			at.add(pos[k]);
			was.add(old);
			now.add(state[k]);
			level.setBlock(p, state[k], FLAGS);
		}
		Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomesWere = biomes(level, biomes), biomesNow = new HashMap<>();
		biomesWere.forEach((chunk, sections) -> sections.keySet().forEach(y -> biomesNow.computeIfAbsent(chunk, c -> new HashMap<>()).put(y, biomes.get(chunk).get(y))));
		return new Written(at.stream().mapToLong(Long::longValue).toArray(), was.toArray(BlockState[]::new), now.toArray(BlockState[]::new), biomesWere, biomesNow);
	}

	/**
	 * Writes {@code to} where the world still holds {@code from}, the last block first, and gives the sections their
	 * {@code biomes}: a change undone ({@code from} what it wrote, {@code to} what it replaced) or redone, without
	 * touching what was changed since. Returns the blocks written.
	 */
	public static int swap(ServerLevel level, long[] pos, BlockState[] from, BlockState[] to, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		int n = 0;
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int k = pos.length - 1; k >= 0; k--) {
			p.set(pos[k]);
			if (level.getBlockState(p) != from[k]) continue;
			level.setBlock(p, to[k], FLAGS);
			n++;
		}
		biomes(level, biomes);
		return n;
	}

	/**
	 * Boxes around what changed, {@code x0, y0, z0, x1, y1, z1} each: a column each, or a square of 16, 128 or 1,024
	 * blocks each, the smallest that gives no more than {@link #COLUMNS} boxes, so that a large change stays quick to
	 * send and to draw.
	 */
	static int[] boxes(long[] pos) {
		Map<Long, int[]> columns = new HashMap<>();
		for (long p : pos) span(columns, ChunkPos.pack(BlockPos.getX(p), BlockPos.getZ(p)), BlockPos.getY(p));
		int shift = 0;
		for (int by : new int[] {4, 7, 10}) {
			if (columns.size() <= COLUMNS) break;
			Map<Long, int[]> coarser = new HashMap<>();
			int step = by - shift;
			columns.forEach((cell, ys) -> {
				long key = ChunkPos.pack(ChunkPos.getX(cell) >> step, ChunkPos.getZ(cell) >> step);
				span(coarser, key, ys[0]);
				span(coarser, key, ys[1]);
			});
			columns = coarser;
			shift = by;
		}
		int[] out = new int[columns.size() * 6];
		int size = 1 << shift, i = 0;
		for (Map.Entry<Long, int[]> e : columns.entrySet()) {
			long c = e.getKey();
			int x = ChunkPos.getX(c) << shift, z = ChunkPos.getZ(c) << shift;
			int[] ys = e.getValue();
			System.arraycopy(new int[] {x, ys[0], z, x + size, ys[1] + 1, z + size}, 0, out, i, 6);
			i += 6;
		}
		return out;
	}

	private static void span(Map<Long, int[]> m, long key, int y) {
		int[] ys = m.computeIfAbsent(key, k -> new int[] {y, y});
		ys[0] = Math.min(ys[0], y);
		ys[1] = Math.max(ys[1], y);
	}

	/** Gives whole sections their biomes, and sends the chunks' biomes to the players; returns those replaced. */
	static Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes(ServerLevel level, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> was = new HashMap<>();
		List<ChunkAccess> changed = new ArrayList<>();
		// Biomes kept from before the world was left and rejoined (an undo, a preview) are the old server's: sent as they are, the client reads id -1 and disconnects.
		Registry<Biome> registry = level.registryAccess().lookupOrThrow(Registries.BIOME);
		biomes.forEach((key, sections) -> {
			LevelChunk chunk = level.getChunk(ChunkPos.getX(key), ChunkPos.getZ(key));
			Map<Integer, PalettedContainerRO<Holder<Biome>>> old = new HashMap<>();
			sections.keySet().forEach(y -> {
				int i = chunk.getSectionIndexFromSectionY(y);
				if (i >= 0 && i < chunk.getSections().length) old.put(y, chunk.getSection(i).getBiomes());
			});
			if (old.isEmpty()) return;
			// Each section's biomes are made anew, so the containers kept in `old` stay as they were.
			chunk.fillBiomesFromNoise((x, y, z) -> {
				PalettedContainerRO<Holder<Biome>> to = sections.get(QuartPos.toSection(y));
				return to != null ? registry.getOrThrow(to.get(x & 3, y & 3, z & 3).unwrapKey().orElseThrow()) : chunk.getNoiseBiome(x, y, z);
			});
			chunk.markUnsaved();
			was.put(key, old);
			changed.add(chunk);
		});
		if (!changed.isEmpty()) level.getChunkSource().chunkMap.resendBiomesForChunks(changed);
		return was;
	}

	/** A section's biomes; for tests. */
	static PalettedContainerRO<Holder<Biome>> biomesOf(ServerLevel level, BlockPos pos) {
		LevelChunk chunk = level.getChunkAt(pos);
		LevelChunkSection s = chunk.getSection(chunk.getSectionIndex(pos.getY()));
		return s.getBiomes();
	}
}
