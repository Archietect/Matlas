package massif.mod;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.SectionPos;
import net.minecraft.gizmos.GizmoStyle;
import net.minecraft.gizmos.Gizmos;
import net.minecraft.gizmos.TextGizmo;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.Vec3;

/**
 * Massif's eye in the game: a ball where Massif looks from, named after the player, its face turned to what
 * it looks at, an arrow to the block under Massif's pointer, and, for its 2D map, the outline of what the map shows
 * laid over the land, with the lines from the eye to its corners. Drawn each tick, gliding to where Massif says.
 */
final class Eye {
	private static final int SEGMENTS = 16, STACKS = 14, SLICES = 24;
	/**
	 * The ball's radius; the distance past which it shows as a dot instead; and the one past which what is drawn for
	 * the screen (the dot, the name) keeps its size there.
	 */
	private static final double R = 0.8, FAR = 512, SCREEN = 64;
	private Vec3 eye, look, middle;

	void draw(Minecraft mc, Link.View view, String name, int color) {
		if (view == null || mc.player == null || mc.level == null) {
			eye = look = middle = null;
			return;
		}
		Vec3 e = at(view.eye()), t = at(view.target());
		eye = eye == null ? e : eye.lerp(e, 0.5);
		look = look == null ? t : look.lerp(t, 0.5);
		Vec3 cam = mc.gameRenderer.mainCamera().position();
		double away = cam.distanceTo(eye);
		boolean afar = away > FAR;
		double r = R;
		// In the player's colour, which outlines their changes for everyone.
		int line = 0xE0000000 | color;
		// Its face turns to what it looks at.
		Vec3 ahead = look.subtract(eye);
		ahead = ahead.lengthSqr() > 1e-6 ? ahead.normalize() : new Vec3(0, 0, 1);
		Vec3 side = ahead.cross(new Vec3(0, 1, 0));
		side = side.lengthSqr() < 1e-6 ? new Vec3(1, 0, 0) : side.normalize();
		Vec3 up = side.cross(ahead);
		// Far off, a dot and the name, drawn as if at SCREEN towards it, never past what the game draws.
		Vec3 shown = afar ? cam.add(eye.subtract(cam).normalize().scale(SCREEN)) : eye;
		if (afar) Gizmos.point(shown, 0xFF000000 | color, 12).setAlwaysOnTop();
		else {
			ball(cam, r, color, side, up, ahead);
			face(cam, r, side, up, ahead);
		}
		// A ring on the ground below it, with a line down to it, so its place in the world reads even from afar or through fog.
		double gy = ground(mc.level, eye.x, eye.z, Double.NaN) + 0.05;
		if (!Double.isNaN(gy)) {
			Gizmos.circle(new Vec3(eye.x, gy, eye.z), (float) r, GizmoStyle.stroke(line, 2)).setAlwaysOnTop();
			Gizmos.line(eye.add(0, -r, 0), new Vec3(eye.x, gy, eye.z), 0x80000000 | color, 1.5f).setAlwaysOnTop();
		}
		// Where it looks.
		if (look.distanceTo(eye) > r) {
			Gizmos.arrow(eye.add(ahead.scale(r * 1.05)), look, line, 2).setAlwaysOnTop();
			Gizmos.circle(look.add(0, 0.05, 0), 1.5f, GizmoStyle.strokeAndFill(line, 2, 0x40000000 | color)).setAlwaysOnTop();
		}
		// The name keeps its size on the screen.
		float scale = 3 * TextGizmo.Style.DEFAULT_SCALE * (afar ? 1 : (float) Math.max(1, away / SCREEN));
		Gizmos.billboardText(name, shown.add(0, (afar ? 0 : r + 0.4) + scale * 6, 0), TextGizmo.Style.forColorAndCentered(0xFFFFFFFF).withScale(scale)).setAlwaysOnTop();
		if (view.center() == null) middle = null;
		else {
			middle = middle == null ? at(view.center()) : middle.lerp(at(view.center()), 0.5);
			if (!afar) sight(0x90000000 | color);
		}
		if (view.area() != null && view.area().length == 4) area(mc.level, view.area(), 0x90000000 | color);
	}

	/** What a 3D view sees: the pyramid from the eye towards the view's middle, open as Massif's camera. */
	private void sight(int color) {
		Vec3 axis = middle.subtract(eye);
		double length = axis.length();
		if (length < 1e-3) return;
		Vec3 ahead = axis.scale(1 / length), side = ahead.cross(new Vec3(0, 1, 0));
		side = side.lengthSqr() < 1e-6 ? new Vec3(1, 0, 0) : side.normalize();
		Vec3 up = side.cross(ahead);
		// Massif's camera: 70 degrees walking (its middle within 2 blocks), else 50.
		// shortcut: the view's shape is taken for 16:9; send it from Massif if that misleads.
		double depth = Math.clamp(length, 8, 48), h = Math.tan(Math.toRadians(length < 2 ? 70 : 50) / 2) * depth, w = h * 16 / 9;
		Vec3 mid = eye.add(ahead.scale(depth)), right = side.scale(w), top = up.scale(h);
		Vec3[] c = {mid.add(right).add(top), mid.subtract(right).add(top), mid.subtract(right).subtract(top), mid.add(right).subtract(top)};
		for (int k = 0; k < 4; k++) {
			Gizmos.line(eye, c[k], color, 1.5f).setAlwaysOnTop();
			Gizmos.line(c[k], c[(k + 1) % 4], color, 1.5f).setAlwaysOnTop();
		}
	}

	/** A solid ball, lit from above, its facets lined up with the face. */
	private void ball(Vec3 cam, double r, int color, Vec3 side, Vec3 up, Vec3 ahead) {
		Vec3 light = new Vec3(0.3, 0.9, 0.3).normalize();
		Vec3[][] p = new Vec3[STACKS + 1][SLICES + 1];
		for (int i = 0; i <= STACKS; i++) {
			double lat = -Math.PI / 2 + i * Math.PI / STACKS;
			for (int j = 0; j <= SLICES; j++) {
				double lon = j * 2 * Math.PI / SLICES;
				p[i][j] = side.scale(Math.cos(lat) * Math.cos(lon)).add(up.scale(Math.sin(lat))).add(ahead.scale(Math.cos(lat) * Math.sin(lon)));
			}
		}
		for (int i = 0; i < STACKS; i++) {
			for (int j = 0; j < SLICES; j++) {
				Vec3 n = p[i][j].add(p[i + 1][j + 1]).normalize();
				quad(cam, r, p[i][j], p[i][j + 1], p[i + 1][j + 1], p[i + 1][j], shade(color, 0.6 + 0.4 * Math.max(0, n.dot(light))));
			}
		}
	}

	/** Two eyes with their pupils and a glint, and a smile, lying on the side of the ball that looks ahead. */
	private void face(Vec3 cam, double r, Vec3 side, Vec3 up, Vec3 ahead) {
		for (int k = -1; k <= 1; k += 2) {
			disc(cam, r * 1.02, side, up, ahead, k * 0.36, 0.18, 0.23, 0xFFFFFFFF);
			disc(cam, r * 1.03, side, up, ahead, k * 0.33, 0.17, 0.12, 0xFF151515);
			disc(cam, r * 1.04, side, up, ahead, k * 0.33 + 0.04, 0.22, 0.038, 0xFFFFFFFF);
		}
		Vec3 prev = null;
		for (int k = -5; k <= 5; k++) {
			double u = k * 0.05;
			Vec3 dir = ahead.add(side.scale(u)).add(up.scale(u * u * 2.2 - 0.34)).normalize();
			Vec3 q = eye.add(dir.scale(r * 1.02));
			if (prev != null && dir.dot(cam.subtract(q)) > 0) Gizmos.line(prev, q, 0xFF151515, 3).setAlwaysOnTop();
			prev = q;
		}
	}

	/**
	 * A round patch on the ball, {@code (x, y)} off the middle of the face. A triangle fan, not facets: the game sorts
	 * facets by distance and would paint parts of the ball over them, while fans are drawn after all facets.
	 */
	private void disc(Vec3 cam, double r, Vec3 side, Vec3 up, Vec3 ahead, double x, double y, double size, int fill) {
		Vec3 mid = ahead.add(side.scale(x)).add(up.scale(y)).normalize();
		if (mid.dot(cam.subtract(eye.add(mid.scale(r)))) <= 0) return;
		Vec3[] fan = new Vec3[SLICES + 2];
		fan[0] = eye.add(mid.scale(r));
		for (int k = 0; k <= SLICES; k++) {
			double a = k * 2 * Math.PI / SLICES;
			fan[k + 1] = eye.add(ahead.add(side.scale(x + size * Math.cos(a))).add(up.scale(y + size * Math.sin(a))).normalize().scale(r));
		}
		Gizmos.addGizmo((primitives, alpha) -> primitives.addTriangleFan(fan, fill)).setAlwaysOnTop();
	}

	/**
	 * A facet of the ball, its corners as directions from the middle: drawn only when it faces the camera, so that on
	 * top of everything the far side never shows through.
	 */
	private void quad(Vec3 cam, double r, Vec3 a, Vec3 b, Vec3 c, Vec3 d, int fill) {
		Vec3 out = a.add(b).add(c).add(d).normalize();
		if (out.dot(cam.subtract(eye.add(out.scale(r)))) <= 0) return;
		// Counterclockwise seen from outside.
		if (c.subtract(a).cross(d.subtract(b)).dot(out) < 0) {
			Vec3 swap = b;
			b = d;
			d = swap;
		}
		Gizmos.rect(eye.add(a.scale(r)), eye.add(b.scale(r)), eye.add(c.scale(r)), eye.add(d.scale(r)), GizmoStyle.fill(fill)).setAlwaysOnTop();
	}

	private static int shade(int color, double by) {
		return 0xFF000000 | (int) ((color >> 16 & 255) * by) << 16 | (int) ((color >> 8 & 255) * by) << 8 | (int) ((color & 255) * by);
	}

	/** What Massif's 2D map shows: its outline over the land, and the lines from the eye to its corners. */
	private void area(ClientLevel level, double[] a, int color) {
		double[][] corners = {{a[0], a[1]}, {a[2], a[1]}, {a[2], a[3]}, {a[0], a[3]}};
		double y = look.y;
		for (int c = 0; c < 4; c++) {
			double[] from = corners[c], to = corners[(c + 1) % 4];
			Vec3 prev = null;
			for (int k = 0; k <= SEGMENTS; k++) {
				double x = from[0] + (to[0] - from[0]) * k / SEGMENTS, z = from[1] + (to[1] - from[1]) * k / SEGMENTS;
				y = ground(level, x, z, y);
				Vec3 q = new Vec3(x, y + 0.1, z);
				if (prev != null) Gizmos.line(prev, q, color, 2).setAlwaysOnTop();
				else Gizmos.line(eye, q, 0x50000000 | (color & 0xFFFFFF), 1).setAlwaysOnTop();
				prev = q;
			}
		}
	}

	/** The top of the land at a point, or {@code or} where its chunk is not loaded. */
	private static double ground(ClientLevel level, double x, double z, double or) {
		int bx = (int) Math.floor(x), bz = (int) Math.floor(z);
		if (!level.hasChunk(SectionPos.blockToSectionCoord(bx), SectionPos.blockToSectionCoord(bz))) return or;
		return level.getHeight(Heightmap.Types.MOTION_BLOCKING_NO_LEAVES, bx, bz);
	}

	private static Vec3 at(double[] p) {
		return new Vec3(p[0], p[1], p[2]);
	}
}
