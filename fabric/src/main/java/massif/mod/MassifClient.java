package massif.mod;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayConnectionEvents;
import net.fabricmc.fabric.api.client.networking.v1.ClientPlayNetworking;
import net.fabricmc.fabric.api.client.rendering.v1.level.LevelRenderEvents;
import net.minecraft.client.KeyMapping;
import net.minecraft.client.Minecraft;
import net.minecraft.resources.Identifier;

/** G opens the link with Massif; each tick takes what Massif sent and draws what changed; the server's answers go to the link; each frame the players go to Massif. */
public class MassifClient implements ClientModInitializer {
	private static final KeyMapping.Category KEYS = KeyMapping.Category.register(Identifier.fromNamespaceAndPath("massif", "massif"));
	public static final KeyMapping GOD_VIEW = new KeyMapping("key.massif.god_view", InputConstants.KEY_G, KEYS);
	/** Unbound until the player picks keys for them. */
	static final KeyMapping IMPORT_AREA = new KeyMapping("key.massif.import_area", InputConstants.UNKNOWN.getValue(), KEYS);
	static final KeyMapping IMPORT_WORLD = new KeyMapping("key.massif.import_world", InputConstants.UNKNOWN.getValue(), KEYS);

	@Override
	public void onInitializeClient() {
		KeyMappingHelper.registerKeyMapping(GOD_VIEW);
		KeyMappingHelper.registerKeyMapping(IMPORT_AREA);
		KeyMappingHelper.registerKeyMapping(IMPORT_WORLD);
		Commands.register();
		ClientPlayNetworking.registerGlobalReceiver(Net.ToClient.TYPE, (m, ctx) -> Bridge.fromServer(ctx.client(), m.body()));
		ClientPlayConnectionEvents.DISCONNECT.register((handler, mc) -> mc.execute(Bridge::disconnected));
		ClientTickEvents.END_CLIENT_TICK.register(mc -> {
			while (GOD_VIEW.consumeClick()) Bridge.open(mc);
			while (IMPORT_AREA.consumeClick()) Bridge.importKey(mc, false);
			while (IMPORT_WORLD.consumeClick()) Bridge.importKey(mc, true);
			Bridge.tickAll(mc);
			Runnable open = Commands.next;
			Commands.next = null;
			if (open != null) open.run();
		});
		LevelRenderEvents.END_MAIN.register(context -> Players.drawn(Minecraft.getInstance()));
		// Within the game's own collection of the frame's shapes and models.
		LevelRenderEvents.BEFORE_GIZMOS.register(context -> Bridge.eyes(Minecraft.getInstance(), context));
	}
}
