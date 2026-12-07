package massif.mod;

import com.mojang.blaze3d.platform.InputConstants;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keymapping.v1.KeyMappingHelper;
import net.minecraft.client.KeyMapping;
import net.minecraft.resources.Identifier;

/** G opens the link with Massif; each tick takes what Massif sent and draws what changed. */
public class MassifClient implements ClientModInitializer {
	public static final KeyMapping GOD_VIEW = new KeyMapping("key.massif.god_view", InputConstants.KEY_G, KeyMapping.Category.register(Identifier.fromNamespaceAndPath("massif", "massif")));

	@Override
	public void onInitializeClient() {
		KeyMappingHelper.registerKeyMapping(GOD_VIEW);
		ClientTickEvents.END_CLIENT_TICK.register(mc -> {
			while (GOD_VIEW.consumeClick()) Bridge.open(mc);
			Bridge.tickAll(mc);
		});
	}
}
