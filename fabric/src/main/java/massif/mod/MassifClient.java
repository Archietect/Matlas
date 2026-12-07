package massif.mod;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.minecraft.client.KeyMapping;
import net.minecraft.resources.Identifier;

/** G opens the link with Massif; each tick takes what Massif sent and draws what changed; the server's answers go to the link. */
public class MassifClient implements ClientModInitializer {
	public static final KeyMapping GOD_VIEW = new KeyMapping("key.massif.god_view", InputConstants.KEY_G, KeyMapping.Category.register(Identifier.fromNamespaceAndPath("massif", "massif")));

	@Override
	public void onInitializeClient() {
		KeyMappingHelper.registerKeyMapping(GOD_VIEW);
		ClientPlayNetworking.registerGlobalReceiver(Net.ToClient.TYPE, (m, ctx) -> Bridge.fromServer(ctx.client(), m.body()));
		ClientPlayConnectionEvents.DISCONNECT.register((handler, mc) -> mc.execute(Bridge::disconnected));
		ClientTickEvents.END_CLIENT_TICK.register(mc -> {
			while (GOD_VIEW.consumeClick()) Bridge.open(mc);
			Bridge.tickAll(mc);
		});
	}
}
