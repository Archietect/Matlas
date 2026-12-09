package massif.mod;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.SectionPos;
import net.minecraft.gizmos.GizmoStyle;
import net.minecraft.gizmos.Gizmos;
import net.minecraft.gizmos.TextGizmo;
import net.minecraft.world.level.levelgen.Heightmap;
import net.minecraft.world.phys.AABB;
import net.minecraft.world.phys.Vec3;

/**
 * Massif's eye in the game: a sphere where Massif looks from, named after the player, its two eyes turned to what
 * it looks at, an arrow to the block under Massif's pointer, and, for its 2D map, the outline of what the map shows
 * laid over the land, with the lines from the eye to its corners. Drawn each tick, gliding to where Massif says.
 */
final class Eye {
	private static final int SEGMENTS = 16;
	private Vec3 eye, look;

	void draw(Minecraft mc, Link.View view, String name, int color) {
		if (view == null || mc.player == null || mc.level == null) {
			eye = look = null;
			return;
		}
		Vec3 e = at(view.eye()), t = at(view.target());
		eye = eye == null ? e : eye.lerp(e, 0.5);
		look = look == null ? t : look.lerp(t, 0.5);
		double far = mc.player.getEyePosition().distanceTo(eye);
		// Seen from afar it keeps a size on the screen.
		double r = Math.clamp(far * 0.025, 0.6, 16);
		// In the player's colour, which outlines their changes for everyone.
		int line = 0xE0000000 | color;
		// The sphere: its circles of latitude, and eight half meridians.
		GizmoStyle ring = GizmoStyle.stroke(line, 2);
		for (int i = -3; i <= 3; i++) {
			double lat = i * Math.PI / 8;
			Gizmos.circle(eye.add(0, r * Math.sin(lat), 0), (float) (r * Math.cos(lat)), ring).setAlwaysOnTop();
		}
		for (int m = 0; m < 8; m++) {
			double lon = m * Math.PI / 4;
			Vec3 prev = null;
			for (int k = 0; k <= SEGMENTS; k++) {
				double lat = -Math.PI / 2 + k * Math.PI / SEGMENTS;
				Vec3 q = eye.add(r * Math.cos(lat) * Math.cos(lon), r * Math.sin(lat), r * Math.cos(lat) * Math.sin(lon));
				if (prev != null) Gizmos.line(prev, q, line, 1.5f).setAlwaysOnTop();
				prev = q;
			}
		}
		// A ring on the ground below it, with a line down to it, so its place in the world reads even from afar or through fog.
		double gy = ground(mc.level, eye.x, eye.z, eye.y) + 0.05;
		Gizmos.circle(new Vec3(eye.x, gy, eye.z), (float) r, ring).setAlwaysOnTop();
		Gizmos.line(eye, new Vec3(eye.x, gy, eye.z), 0x80000000 | color, 1.5f).setAlwaysOnTop();
		// Its eyes, on the side facing what it looks at.
		Vec3 ahead = look.subtract(eye);
		if (ahead.lengthSqr() > 1e-6) {
			ahead = ahead.normalize();
			Vec3 side = ahead.cross(new Vec3(0, 1, 0));
			side = side.lengthSqr() < 1e-6 ? new Vec3(1, 0, 0) : side.normalize();
			Vec3 up = side.cross(ahead);
			double s = r * 0.16;
			for (int k = -1; k <= 1; k += 2) {
				Vec3 c = eye.add(ahead.scale(r * 0.9)).add(side.scale(k * r * 0.38)).add(up.scale(r * 0.22));
				Gizmos.cuboid(new AABB(c.subtract(s, s, s), c.add(s, s, s)), GizmoStyle.strokeAndFill(0xFF202020, 1, 0xF0FFFFFF)).setAlwaysOnTop();
				Vec3 p = c.add(ahead.scale(s));
				Gizmos.cuboid(new AABB(p.subtract(s / 2, s / 2, s / 2), p.add(s / 2, s / 2, s / 2)), GizmoStyle.fill(0xFF101010)).setAlwaysOnTop();
			}
			// Where it looks.
			Gizmos.arrow(eye.add(ahead.scale(r)), look, line, 2).setAlwaysOnTop();
			Gizmos.circle(look.add(0, 0.05, 0), 1.5f, GizmoStyle.strokeAndFill(line, 2, 0x40000000 | color)).setAlwaysOnTop();
		}
		float scale = (float) Math.max(1, far / 20) * TextGizmo.Style.DEFAULT_SCALE;
		Gizmos.billboardText(name, eye.add(0, r + 0.4 + scale * 6, 0), TextGizmo.Style.forColorAndCentered(0xFFFFFFFF).withScale(scale)).setAlwaysOnTop();
		if (view.area() != null && view.area().length == 4) area(mc.level, view.area(), 0x90000000 | color);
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
				if (prev != null) Gizmos.line(prev, q, color, 2);
				else Gizmos.line(eye, q, 0x50000000 | (color & 0xFFFFFF), 1);
				prev = q;
			}
		}
	}

	/** The top of the land at a point, or {@code or} where its chunk is not loaded. */
	private static double ground(ClientLevel level, double x, double z, double or) {
		int bx = (int) Math.floor(x), bz = (int) Math.floor(z);
		if (!level.hasChunk(SectionPos.blockToSectionCoord(bx), SectionPos.blockToSectionCoord(bz))) return or;
		return level.getHeight(Heightmap.Types.MOTION_BLOCKING, bx, bz);
	}

	private static Vec3 at(double[] p) {
		return new Vec3(p[0], p[1], p[2]);
	}
}
