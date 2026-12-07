use crate::font::draw_text_centered;
use crate::geom::{fill_path_xf, optical_stroke, rounded_rect, stroke_path_xf, BBoxAcc};
use pet_core::{project_25d, RigAnchors, SimSnapshot, Vec3};
use tiny_skia::{Color, PathBuilder, Pixmap, Transform};

/// Pass 8a: Crisp compact tilted 2.5D white keycap pop-up badges (LittleOne style).
pub fn draw_popups(
    pixmap: &mut Pixmap,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    for pop in &sim.popups {
        let t = (pop.age / pop.ttl).clamp(0.0, 1.0);
        let alpha = if t < 0.12 {
            t / 0.12
        } else if t > 0.72 {
            (1.0 - t) / 0.28
        } else {
            1.0
        }
        .clamp(0.0, 1.0);

        let pos = project_25d(Vec3::new(pop.x, pop.y, 28.0), wf, hf);
        let pop_scale = if t < 0.15 {
            0.78 + (t / 0.15) * 0.22
        } else {
            1.0 - t * 0.08
        };
        let cap_w = if pop.wide {
            42.0 * s * pop_scale
        } else if pop.label.len() > 2 {
            28.0 * s * pop_scale
        } else {
            18.5 * s * pop_scale
        };
        let cap_h = 17.5 * s * pop_scale;

        // Playful deterministic subtle tilt per popup (derived from horizontal velocity)
        let tilt_deg = (pop.vx * 0.9).clamp(-9.0, 9.0);
        let xf = Transform::from_rotate(tilt_deg).post_translate(pos.x, pos.y);

        let pad = 6.0 * s;
        bbox.include_rect(
            pos.x - cap_w * 0.5 - pad,
            pos.y - cap_h * 0.5 - pad,
            cap_w + pad * 2.0,
            cap_h + pad * 2.4,
        );

        if let Some(skirt) = rounded_rect(
            -cap_w * 0.5,
            -cap_h * 0.5 + 2.2 * s,
            cap_w,
            cap_h,
            4.2 * s,
        ) {
            fill_path_xf(
                pixmap,
                &skirt,
                Color::from_rgba(0.12, 0.13, 0.17, alpha * 0.90).unwrap(),
                xf,
                None,
                aa,
            );
        }
        if let Some(face) = rounded_rect(-cap_w * 0.5, -cap_h * 0.5, cap_w, cap_h, 4.2 * s) {
            fill_path_xf(
                pixmap,
                &face,
                Color::from_rgba(0.97, 0.98, 0.99, alpha).unwrap(),
                xf,
                None,
                aa,
            );
            stroke_path_xf(
                pixmap,
                &face,
                Color::from_rgba(0.14, 0.15, 0.19, alpha).unwrap(),
                optical_stroke(1.15, s),
                xf,
                None,
                aa,
            );
        }
        let font_h = if pop.label.len() > 2 {
            6.2 * s * pop_scale
        } else {
            9.2 * s * pop_scale
        };
        draw_text_centered(
            pixmap,
            &pop.label,
            pos.x,
            pos.y - 0.3 * s,
            font_h,
            Color::from_rgba(0.10, 0.12, 0.15, alpha).unwrap(),
            1.15,
        );
    }
}

/// Pass 8b: Crisp outlined floating Drowsy `Z` sleep particles.
pub fn draw_sleep_particles(
    pixmap: &mut Pixmap,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    bbox: &mut BBoxAcc,
) {
    for zp in &sim.sleep_particles {
        let t = (zp.age / zp.ttl).clamp(0.0, 1.0);
        let alpha = ((t / 0.2).min(1.0) * ((1.0 - t) / 0.35).min(1.0)).clamp(0.0, 1.0);
        let pos = project_25d(Vec3::new(zp.x, zp.y, 18.0), wf, hf);
        let size = 13.5 * zp.scale * s;
        bbox.include_circle(pos, size * 1.15);

        draw_text_centered(
            pixmap,
            "Z",
            pos.x,
            pos.y,
            size,
            Color::from_rgba(0.14, 0.16, 0.22, alpha * 0.90).unwrap(),
            2.3,
        );
        draw_text_centered(
            pixmap,
            "Z",
            pos.x,
            pos.y,
            size,
            Color::from_rgba(0.95, 0.96, 1.0, alpha * 0.98).unwrap(),
            1.15,
        );
    }
}

/// Pass 8c: Reaction overlays: a floating heart when greeting you after unlock, and a small
/// "BREAK?" speech bubble for the optional break reminder.
pub fn draw_reaction_overlays(
    pixmap: &mut Pixmap,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    let head = RigAnchors::HEAD_BASE_CENTER;
    if sim.greet_t > 0.02 {
        let rise = (sim.time_sec * 0.9).fract();
        let c = project_25d(
            Vec3::new(head.x + 40.0, head.y - 50.0 - rise * 14.0, 20.0),
            wf,
            hf,
        );
        let r = (5.5 + sim.greet_t * 1.5) * s;
        let mut pb = PathBuilder::new();
        pb.move_to(c.x, c.y + r * 0.95);
        pb.cubic_to(c.x - r * 1.6, c.y - r * 0.1, c.x - r * 0.8, c.y - r * 1.25, c.x, c.y - r * 0.45);
        pb.cubic_to(c.x + r * 0.8, c.y - r * 1.25, c.x + r * 1.6, c.y - r * 0.1, c.x, c.y + r * 0.95);
        pb.close();
        if let Some(heart) = pb.finish() {
            let a = sim.greet_t * (1.0 - rise * 0.6);
            fill_path_xf(pixmap, &heart, Color::from_rgba(0.94, 0.33, 0.47, a).unwrap(), Transform::identity(), None, aa);
            stroke_path_xf(
                pixmap,
                &heart,
                Color::from_rgba(1.0, 1.0, 1.0, 0.9 * a).unwrap(),
                optical_stroke(1.2, s),
                Transform::identity(),
                None,
                aa,
            );
        }
        bbox.include_circle(c, r * 2.0);
    }

    if sim.break_nudge_t > 0.02 {
        let a = sim.break_nudge_t.clamp(0.0, 1.0);
        let anchor = project_25d(Vec3::new(head.x + 36.0, head.y - 22.0, 20.0), wf, hf);
        let bw = 62.0 * s;
        let bh = 22.0 * s;
        let bx = anchor.x + 8.0 * s;
        let by = anchor.y - 52.0 * s + (1.0 - a) * 6.0 * s;
        let fill_c = Color::from_rgba(1.0, 1.0, 1.0, 0.96 * a).unwrap();
        let ink = Color::from_rgba(0.13, 0.14, 0.18, a).unwrap();
        // Pointer tail toward the cat's head
        let mut tail = PathBuilder::new();
        tail.move_to(bx + 10.0 * s, by + bh - 1.0 * s);
        tail.line_to(anchor.x + 2.0 * s, anchor.y - 18.0 * s);
        tail.line_to(bx + 20.0 * s, by + bh - 1.0 * s);
        tail.close();
        if let Some(t) = tail.finish() {
            fill_path_xf(pixmap, &t, fill_c, Transform::identity(), None, aa);
            stroke_path_xf(pixmap, &t, ink, optical_stroke(1.1, s), Transform::identity(), None, aa);
        }
        if let Some(b) = rounded_rect(bx, by, bw, bh, 9.0 * s) {
            fill_path_xf(pixmap, &b, fill_c, Transform::identity(), None, aa);
            stroke_path_xf(pixmap, &b, ink, optical_stroke(1.1, s), Transform::identity(), None, aa);
        }
        // Re-cover the tail seam so the bubble reads as one shape
        if let Some(seam) = rounded_rect(bx + 9.0 * s, by + bh - 4.0 * s, 12.5 * s, 3.2 * s, 1.0 * s) {
            fill_path_xf(pixmap, &seam, fill_c, Transform::identity(), None, aa);
        }
        draw_text_centered(pixmap, "BREAK?", bx + bw * 0.5, by + bh * 0.5, 10.0 * s, ink, 1.0);
        bbox.include_rect(bx - 2.0 * s, by - 2.0 * s, bw + 4.0 * s, bh + 30.0 * s);
        bbox.include_circle(anchor, 20.0 * s);
    }
}
