package massif.mod;

import java.util.ArrayList;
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

	private WorldBridge() {}

	/** What a write replaced, to put it back: blocks, and the biomes of the sections it changed. */
	public record Written(long[] pos, BlockState[] was, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomesWere) {
		public int blocks() {
			return pos.length;
		}
	}

	// shortcut: a block with a block entity (a chest, a sign) is written empty, as Massif's export data for it is not read; read the chunk's block_entities when Massif places them.
	public static Written write(ServerLevel level, long[] pos, BlockState[] state, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		List<Long> at = new ArrayList<>();
		List<BlockState> was = new ArrayList<>();
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int k = 0; k < pos.length; k++) {
			p.set(pos[k]);
			BlockState old = level.getBlockState(p);
			if (old == state[k] || level.isOutsideBuildHeight(p)) continue;
			at.add(pos[k]);
			was.add(old);
			level.setBlock(p, state[k], FLAGS);
		}
		return new Written(at.stream().mapToLong(Long::longValue).toArray(), was.toArray(BlockState[]::new), biomes(level, biomes));
	}

	/** Puts back what {@link #write} replaced, the last block written first. */
	public static void revert(ServerLevel level, Written written) {
		BlockPos.MutableBlockPos p = new BlockPos.MutableBlockPos();
		for (int k = written.pos.length - 1; k >= 0; k--) level.setBlock(p.set(written.pos[k]), written.was[k], FLAGS);
		biomes(level, written.biomesWere);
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
