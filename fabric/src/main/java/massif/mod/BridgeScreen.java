package massif.mod;

import java.io.IOException;
import java.nio.file.Path;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.CompletionException;
import net.minecraft.client.gui.GuiGraphicsExtractor;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.components.Tooltip;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.client.input.KeyEvent;
import net.minecraft.network.chat.Component;

/** What G opens: the link with Massif, how its changes come into the world, and what to do with them. */
final class BridgeScreen extends Screen {
	private static final int TEXT = 0xFFE6E6E6, DIM = 0xFFA0A0A0, W = 240;
	private final Bridge b;
	private Button mode, apply, discard, undo, redo, area, whole, sync, rejoin;
	/** Laid out with the Admin button: the server said the player is an admin. */
	private boolean admin;

	BridgeScreen(Bridge b) {
		super(Component.translatable("massif.title"));
		this.b = b;
	}

	@Override
	protected void init() {
		int x = (width - W) / 2, y = top() + 74, half = (W - 4) / 2;
		mode = addRenderableWidget(Button.builder(Component.empty(), e -> b.mode(minecraft, b.mode == Bridge.Mode.LIVE ? Bridge.Mode.PREVIEW : Bridge.Mode.LIVE)).bounds(x, y, W, 20).build());
		apply = addRenderableWidget(Button.builder(Component.empty(), e -> b.applyPreview(minecraft)).bounds(x, y += 24, half, 20).build());
		discard = addRenderableWidget(Button.builder(Component.translatable("massif.discard"), e -> b.discardPreview(minecraft)).bounds(x + half + 4, y, half, 20).build());
		undo = addRenderableWidget(Button.builder(Component.translatable("massif.undo"), e -> b.undo(minecraft)).bounds(x, y += 24, half, 20).tooltip(Tooltip.create(Component.translatable("massif.undo.tip"))).build());
		redo = addRenderableWidget(Button.builder(Component.translatable("massif.redo"), e -> b.redo(minecraft)).bounds(x + half + 4, y, half, 20).build());
		area = addRenderableWidget(Button.builder(Component.translatable("massif.new_area"), e -> b.request(minecraft)).bounds(x, y += 24, half, 20).tooltip(Tooltip.create(Component.translatable("massif.new_area.tip"))).build());
		whole = addRenderableWidget(Button.builder(Component.translatable("massif.whole_world"), e -> b.request(minecraft, true)).bounds(x + half + 4, y, half, 20).tooltip(Tooltip.create(Component.translatable("massif.whole_world.tip", MassifServer.MOST))).build());
		sync = addRenderableWidget(Button.builder(Component.empty(), e -> b.sync(!b.sync)).bounds(x, y += 24, half, 20).tooltip(Tooltip.create(Component.translatable("massif.sync.tip"))).build());
		addRenderableWidget(Button.builder(Component.translatable("massif.find"), e -> find()).bounds(x + half + 4, y, half, 20).build());
		admin = Bridge.standing != null && Bridge.standing.admin();
		if (admin) addRenderableWidget(Button.builder(Component.translatable("massif.admin.open"), e -> minecraft.gui.setScreen(new AdminScreen(this))).bounds(x, y + 24, (W - 8) / 3, 20).build());
		y += 24;
		int w = admin ? (W - 8) / 3 : half, at = admin ? x + w + 4 : x;
		addRenderableWidget(Button.builder(Component.translatable("massif.options"), e -> minecraft.gui.setScreen(new SettingsScreen(this))).bounds(at, y, w, 20).build());
		addRenderableWidget(Button.builder(Component.translatable("massif.back"), e -> onClose()).bounds(at + w + 4, y, w, 20).build());
		rejoin = addRenderableWidget(Button.builder(Component.translatable("massif.rejoin"), e -> b.rejoin(minecraft)).bounds(x, y += 24, W, 20).build());
		refresh();
	}

	/** Massif's executable picked by the player, kept for the next times, and Massif opened. */
	private void find() {
		var mc = minecraft;
		CompletableFuture.supplyAsync(() -> {
			try {
				Path picked = Link.pickMassif();
				if (picked != null) Link.chooseMassif(mc.gameDirectory.toPath().resolve("config"), picked);
				return picked;
			} catch (IOException | InterruptedException e) {
				throw new CompletionException(e);
			}
		}).whenCompleteAsync((picked, error) -> {
			if (error != null) b.status = Component.translatable("massif.status.failed", String.valueOf(error.getCause().getMessage()));
			else if (picked != null) b.launch(mc);
		}, mc);
	}

	private void refresh() {
		boolean live = b.mode == Bridge.Mode.LIVE, idle = !b.busy && b.request != null;
		mode.setMessage(Component.translatable(live ? "massif.mode.live" : "massif.mode.preview"));
		mode.setTooltip(Tooltip.create(Component.translatable(live ? "massif.mode.live.tip" : "massif.mode.preview.tip")));
		apply.setMessage(Component.translatable("massif.apply", b.preview.size()));
		apply.active = discard.active = idle && !b.preview.isEmpty();
		// Massif open: its own history; closed: the player's changes in the server's log.
		boolean open = b.massifOpen();
		Bridge.Standing s = Bridge.standing;
		undo.active = !b.busy && (open || s != null && s.undos() > 0);
		redo.active = !b.busy && (open || s != null && s.redos() > 0);
		area.active = whole.active = !b.asking;
		sync.setMessage(Component.translatable(b.sync ? "massif.sync.on" : "massif.sync.off"));
		rejoin.visible = b.rejoin;
		if (admin != (s != null && s.admin())) rebuildWidgets();
	}

	@Override
	public void tick() {
		refresh();
	}

	@Override
	public boolean keyPressed(KeyEvent e) {
		if (MassifClient.GOD_VIEW.matches(e)) {
			onClose();
			return true;
		}
		return super.keyPressed(e);
	}

	/** The top of the title: the status (two lines), the help (three) and the seven rows of buttons below it, centred. */
	private int top() {
		return Math.max(8, (height - 74 - 7 * 24) / 2);
	}

	@Override
	public void extractRenderState(GuiGraphicsExtractor g, int mouseX, int mouseY, float partialTick) {
		int x = (width - W) / 2, top = top();
		g.centeredText(font, title, width / 2, top, TEXT);
		// The player's colour, which outlines their changes for everyone.
		int t = (width - font.width(title)) / 2 - 14;
		g.fill(t, top - 1, t + 9, top + 8, 0xFF000000 | Bridge.color());
		g.textWithWordWrap(font, b.status, x, top + 14, W, TEXT);
		g.textWithWordWrap(font, Component.translatable("massif.help"), x, top + 38, W, DIM);
		super.extractRenderState(g, mouseX, mouseY, partialTick);
	}

	@Override
	public boolean isPauseScreen() {
		return false;
	}
}
