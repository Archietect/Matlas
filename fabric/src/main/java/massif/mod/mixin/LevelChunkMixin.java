package massif.mod.mixin;

import massif.mod.MassifServer;
import net.minecraft.core.BlockPos;
import net.minecraft.server.level.ServerLevel;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.chunk.LevelChunk;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/** Every block a server's world changes, whoever changes it: its chunk goes to the Massifs kept in sync (see {@link MassifServer#touched}). */
@Mixin(LevelChunk.class)
abstract class LevelChunkMixin {
	@Inject(method = "setBlockState", at = @At("RETURN"))
	private void massif$touched(BlockPos pos, BlockState state, int flags, CallbackInfoReturnable<BlockState> cir) {
		LevelChunk chunk = (LevelChunk) (Object) this;
		// Null: nothing changed.
		if (cir.getReturnValue() != null && chunk.getLevel() instanceof ServerLevel level) MassifServer.touched(level, chunk.getPos().pack());
	}
}
