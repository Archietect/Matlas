package massif.mod;

import java.io.IOException;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import java.util.Objects;
import java.util.TreeSet;
import net.minecraft.core.BlockPos;
import net.minecraft.core.Holder;
import net.minecraft.nbt.CompoundTag;
import net.minecraft.nbt.ListTag;
import net.minecraft.nbt.NbtOps;
import net.minecraft.nbt.Tag;
import net.minecraft.resources.ResourceKey;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.Level;
import net.minecraft.world.level.biome.Biome;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.PalettedContainer;
import net.minecraft.world.level.chunk.PalettedContainerFactory;
import net.minecraft.world.level.chunk.PalettedContainerRO;
import net.minecraft.world.level.chunk.storage.RegionFileStorage;
import net.minecraft.world.level.chunk.storage.RegionStorageInfo;
import net.minecraft.world.level.dimension.DimensionType;

/**
 * What each change of Massif's map changes in the world, block by block and biome by biome. A send is compared
 * with what Massif sent before for the same chunks, the land as first imported to begin with: only what Massif
 * changed comes out, whatever tool changed it, and never what an import and an export round off on their way
 * (the same both times). Runs on a thread of its own; nothing here touches the world.
 */
final class Diff {
	/** The blocks to write, and the biomes of whole sections (chunk → section Y → biomes). */
	record Changes(long[] pos, BlockState[] state, Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes) {
		int blocks() {
			return pos.length;
		}

		boolean isEmpty() {
			return pos.length == 0 && biomes.isEmpty();
		}
	}

	private final PalettedContainerFactory factory;
	private final ResourceKey<Level> dimension;
	private final int[] area;
	/** Massif's sections as last seen, block states and biomes: chunk → section Y → section. */
	private final Map<Long, Map<Integer, CompoundTag>> known = new HashMap<>();
	private Path base;
	private volatile int minSection, maxSection;

	Diff(PalettedContainerFactory factory, ResourceKey<Level> dimension, int[] area, int minSection, int maxSection) {
		this.factory = factory;
		this.dimension = dimension;
		this.area = area;
		limits(minSection, maxSection);
	}

	/**
	 * The world's build limits, in sections. What Massif sends past them is kept back, and comes out once the
	 * limits reach it (the world rejoined with Massif's height).
	 */
	void limits(int minSection, int maxSection) {
		this.minSection = minSection;
		this.maxSection = maxSection;
	}

	/** What {@code sent} changes since the send before, or since {@code base} (the land as imported). */
	Changes next(Path base, Path sent) throws IOException {
		if (!base.equals(this.base)) {
			known.clear();
			this.base = base;
		}
		LongArrays out = new LongArrays();
		Map<Long, Map<Integer, PalettedContainerRO<Holder<Biome>>>> biomes = new HashMap<>();
		try (RegionFileStorage from = storage(base); RegionFileStorage to = storage(sent)) {
			for (int cz = area[1]; cz <= area[3]; cz++) {
				for (int cx = area[0]; cx <= area[2]; cx++) {
					ChunkPos pos = new ChunkPos(cx, cz);
					CompoundTag now = to.read(pos);
					if (now == null) continue;
					long key = ChunkPos.pack(cx, cz);
					Map<Integer, CompoundTag> was = known.get(key);
					if (was == null) {
						CompoundTag first = from.read(pos);
						// Not in the land as imported: nothing to compare it with, so nothing of it is trusted.
						if (first == null) continue;
						was = sections(first);
					}
					Map<Integer, CompoundTag> is = sections(now), keep = new HashMap<>(was);
					TreeSet<Integer> ys = new TreeSet<>(was.keySet());
					ys.addAll(is.keySet());
					int min = minSection, max = maxSection;
					for (int y : ys) {
						if (y < min || y > max) continue;
						CompoundTag a = was.get(y), b = is.get(y);
						Tag statesA = a == null ? null : a.get("block_states"), statesB = b == null ? null : b.get("block_states");
						if (!Objects.equals(statesA, statesB)) blocks(cx, y, cz, states(statesA), states(statesB), out);
						Tag biomesA = a == null ? null : a.get("biomes"), biomesB = b == null ? null : b.get("biomes");
						if (biomesA != null && biomesB != null && !biomesA.equals(biomesB)) {
							biomes.computeIfAbsent(key, k -> new HashMap<>()).put(y, factory.biomeContainerCodec().parse(NbtOps.INSTANCE, biomesB).getOrThrow());
						}
						if (b == null) keep.remove(y);
						else keep.put(y, b);
					}
					known.put(key, keep);
				}
			}
		}
		return new Changes(out.pos(), out.states(), biomes);
	}

	private RegionFileStorage storage(Path world) {
		return new RegionFileStorage(new RegionStorageInfo("massif", dimension, "chunk"), DimensionType.getStorageFolder(dimension, world).resolve("region"), false);
	}

	/** A chunk's sections by Y, with only what is compared: their blocks and biomes. */
	private static Map<Integer, CompoundTag> sections(CompoundTag chunk) {
		Map<Integer, CompoundTag> out = new HashMap<>();
		ListTag list = chunk.getListOrEmpty("sections");
		for (int i = 0; i < list.size(); i++) {
			CompoundTag s = list.getCompoundOrEmpty(i), kept = new CompoundTag();
			if (s.get("block_states") != null) kept.put("block_states", s.get("block_states"));
			if (s.get("biomes") != null) kept.put("biomes", s.get("biomes"));
			out.put((int) s.getByteOr("Y", (byte) 0), kept);
		}
		return out;
	}

	/** A section's blocks; air when it has none. */
	private PalettedContainer<BlockState> states(Tag tag) {
		return tag == null ? factory.createForBlockStates() : factory.blockStatesContainerCodec().parse(NbtOps.INSTANCE, tag).getOrThrow();
	}

	private static void blocks(int cx, int sy, int cz, PalettedContainer<BlockState> a, PalettedContainer<BlockState> b, LongArrays out) {
		for (int y = 0; y < 16; y++) {
			for (int z = 0; z < 16; z++) {
				for (int x = 0; x < 16; x++) {
					BlockState s = b.get(x, y, z);
					if (a.get(x, y, z) != s) out.add(BlockPos.asLong((cx << 4) + x, (sy << 4) + y, (cz << 4) + z), s);
				}
			}
		}
	}

	/** Positions and states, growing. */
	private static final class LongArrays {
		private long[] pos = new long[1024];
		private BlockState[] states = new BlockState[1024];
		private int n;

		void add(long p, BlockState s) {
			if (n == pos.length) {
				pos = java.util.Arrays.copyOf(pos, n * 2);
				states = java.util.Arrays.copyOf(states, n * 2);
			}
			pos[n] = p;
			states[n++] = s;
		}

		long[] pos() {
			return java.util.Arrays.copyOf(pos, n);
		}

		BlockState[] states() {
			return java.util.Arrays.copyOf(states, n);
		}
	}
}
