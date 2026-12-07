use crate::geom::{
    build_tapered_ribbon, ellipse_path, eval_cubic, eval_quad, fill_path, optical_stroke,
    stroke_path, BBoxAcc,
};
use crate::palette::{rgb_color, CelPalette};
use pet_core::{project_25d, CatAppearance, MarkingPattern, SimSnapshot, Vec2, Vec3};
use tiny_skia::{Color, PathBuilder, Pixmap};

/// Pass 2: Lush tapered organic S-curve tail behind the torso (built via closed `fill_path`
/// tapered polygon + translucent cel shadow strip, replacing thick `stroke_path` curves).
#[allow(clippy::too_many_arguments)]
pub fn draw_tail_back(
    pixmap: &mut Pixmap,
    app: &CatAppearance,
    pal: &CelPalette,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    let curl = sim.tail_curl_t.clamp(0.0, 1.0);
    // Gentle sway (calms during sleep, perks slightly during patting)
    // Gentle sway (calms during sleep, perks during patting, lashes when stalking the cursor)
    let swish = sim.tail_swish.clamp(0.0, 1.0);
    let sway_amp = (7.4 + sim.purr_intensity * 3.5 + swish * 6.0)
        * (1.0 - sim.sleep_t * 0.65)
        * (1.0 - curl * 0.7);
    let sway = sim.tail_sway_phase.sin() * sway_amp;
    // Tip lags further behind the base when swishing, giving a whip-like follow-through
    let sway2 = (sim.tail_sway_phase - 0.95 - swish * 0.6).sin() * sway_amp * (0.9 + swish * 0.25);

    // Idle tail-tip flick rides on top of the sway
    let flick = sim.tail_flick * 10.0;

    // Compact slender J-hook cat tail emerging smoothly from lower-right hip (LittleOne proportions).
    // While asleep it lies down and wraps forward around the hip toward the tucked paws.
    let wrap = {
        let t = sim.sleep_t.clamp(0.0, 1.0) * (1.0 - curl);
        t * t * (3.0 - 2.0 * t)
    };
    let mix = |awake: Vec3, asleep: Vec3| awake.lerp(asleep, wrap);
    let p0 = project_25d(mix(Vec3::new(26.0, 36.0, -14.0), Vec3::new(30.0, 40.0, -10.0)), wf, hf);
    let c1 = project_25d(
        mix(
            Vec3::new(56.0 + curl * 18.0, 42.0 + sway * 0.35 + curl * 20.0, -10.0),
            Vec3::new(72.0, 44.0 + sway * 0.2, -4.0),
        ),
        wf,
        hf,
    );
    let c2 = project_25d(
        mix(
            Vec3::new(66.0 - curl * 8.0, 22.0 + sway + curl * 48.0, -6.0),
            Vec3::new(70.0, 58.0, 8.0),
        ),
        wf,
        hf,
    );
    let tip = project_25d(
        mix(
            Vec3::new(82.0 + curl * 22.0 + flick * 0.6, 10.0 + sway2 * 1.1 + curl * 72.0 - flick, 4.0),
            Vec3::new(40.0 + sway2 * 0.3, 52.0, 16.0),
        ),
        wf,
        hf,
    );

    const N: usize = 12;
    let mut spine = [Vec2::default(); N];
    let mut half_w = [0.0f32; N];
    for i in 0..N {
        let t = i as f32 / (N - 1) as f32;
        spine[i] = eval_cubic(p0, c1, c2, tip, t);
        // Slender softly tapered cat tail with rounded tip
        let taper = 1.0 + (t * std::f32::consts::PI).sin() * 0.14 - t * 0.18;
        half_w[i] = 5.4 * s * taper;
        bbox.include_circle(spine[i], half_w[i] + 8.0 * s);
    }

    let rib = build_tapered_ribbon(&spine, &half_w, 1, 1, true);
    if let Some(ref body) = rib.body {
        if !pal.is_dark_coat {
            stroke_path(pixmap, body, pal.outline, optical_stroke(1.6, s), aa);
        }
        fill_path(pixmap, body, rgb_color(pal.tail_fill, 1.0), aa);
    }

    // Coat pattern rings / plush tip accents
    if matches!(
        app.marking_pattern,
        MarkingPattern::TabbyStripes | MarkingPattern::Spotted
    ) {
        for &idx in &[4usize, 7, 9] {
            if let Some(band) = ellipse_path(spine[idx].x, spine[idx].y, 5.2 * s, 4.2 * s) {
                fill_path(pixmap, &band, rgb_color(app.marking_color, 0.88), aa);
            }
        }
    } else if matches!(
        app.marking_pattern,
        MarkingPattern::Tuxedo | MarkingPattern::Bicolor | MarkingPattern::Mittens
    ) {
        if let Some(tip_dot) = ellipse_path(spine[N - 1].x, spine[N - 1].y, 6.8 * s, 6.5 * s) {
            fill_path(pixmap, &tip_dot, rgb_color(app.marking_color, 0.96), aa);
        }
    }

    // Translucent underside cel shadow (preserves tabby rings & bicolor tip!)
    if let Some(ref sh) = rib.shadow_strip {
        fill_path(pixmap, sh, pal.cel_shadow_overlay, aa);
    }

    // Subtle rim highlight along upper silhouette (omit bright grey stripe on dark coats for clean matte silhouette)
    if let Some(ref top_edge) = rib.left_edge {
        if !pal.is_dark_coat {
            stroke_path(pixmap, top_edge, pal.cel_highlight_overlay, optical_stroke(1.2, s), aa);
        }
    }
}

/// Pass 7 (Privacy Mode): Organic fuller fluffy scalloped tail curtain emerging smoothly from
/// the cat's right flank and wrapping completely across **100% of all 68 keycaps** (including
/// bottom-right Esc and top-left arrows!) with soft fur scallops, subtle lease-driven crest ripple,
/// and luminance-guaranteed contrast across all 15 presets.
#[allow(clippy::too_many_arguments)]
pub fn draw_tail_front(
    pixmap: &mut Pixmap,
    app: &CatAppearance,
    pal: &CelPalette,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    let t = ((sim.tail_curl_t - 0.08) / 0.92).clamp(0.0, 1.0);
    if t <= 0.01 {
        return;
    }

    // Keyboard keycaps span logical x in [-85..+134], y in [52..100] (projected with depth z in [-28..+28]).
    // Start smoothly wrapped around the right side of the keyboard (`x = +126, y = +79`) emerging from
    // the right flank, and sweep lushly all the way past the left edge (`x = -96, y = +79`)!
    let start = project_25d(Vec3::new(124.0, 77.0, 20.0), wf, hf);
    let end_x = 124.0 - t * 218.0; // reaches -94 logical x -> covers 100% of Esc..Del & Spacebar!
    let end = project_25d(Vec3::new(end_x, 78.0, 26.0), wf, hf);
    let c1 = project_25d(Vec3::new(102.0 - t * 34.0, 82.0, 22.0), wf, hf);
    let c2 = project_25d(Vec3::new(40.0 - t * 98.0, 75.0 + t * 4.0, 26.0), wf, hf);

    // Subtle traveling fur-crest ripple during Manual Privacy activity lease
    let ripple_amp = sim.privacy_tail_ripple * 2.4 * s;
    let ripple_phase = sim.time_sec * 8.5;

    const N: usize = 12;
    let mut upper = [Vec2::default(); N];
    let mut lower = [Vec2::default(); N];
    let mut crest = [Vec2::default(); N];
    let mut spine = [Vec2::default(); N];

    for i in 0..N {
        let u = i as f32 / (N - 1) as f32;
        let pt = eval_cubic(start, c1, c2, end, u);
        spine[i] = pt;
        // Broad plush uniform-to-bushy profile so BOTH right (Esc/1/2) AND left (Arrows/Del)
        // rows are 100% hidden beneath opaque fluffy fur!
        let fullness = 1.02 + (u * std::f32::consts::PI).sin() * 0.24;
        let half_h_up = (26.5 * fullness) * s + ((u * 5.0 - ripple_phase).sin() * ripple_amp);
        let half_h_dn = (26.5 * fullness) * s;
        // Soft natural fur-tuft scallops along upper/lower silhouette
        let puff = if i % 2 == 1 { 4.0 * s } else { -0.6 * s };
        upper[i] = Vec2::new(pt.x, pt.y - half_h_up - puff);
        lower[i] = Vec2::new(pt.x, pt.y + half_h_dn + puff * 0.55);
        crest[i] = Vec2::new(pt.x, pt.y - half_h_up * 0.78 - puff * 0.3);

        bbox.include_circle(upper[i], 14.0 * s);
        bbox.include_circle(lower[i], 14.0 * s);
    }

    // Organic curved root connecting back toward cat's right flank + lush bushy left tail tip
    let root_cap = Vec2::new(start.x + 24.0 * s, start.y - 2.0 * s);
    let root_top = Vec2::new(start.x + 22.0 * s, upper[0].y + 4.0 * s);
    let root_bot = Vec2::new(start.x + 22.0 * s, lower[0].y - 3.0 * s);
    let tip_cap = Vec2::new(end.x - 18.0 * s * t, end.y + 1.0 * s);
    let tip_tuft = Vec2::new(end.x - 16.0 * s * t, end.y - 14.0 * s);
    bbox.include_circle(root_cap, 34.0 * s);
    bbox.include_circle(tip_cap, 34.0 * s);

    // Build closed fluffy scalloped tail curtain polygon
    let mut pb = PathBuilder::new();
    pb.move_to(root_cap.x, root_cap.y);
    pb.quad_to(root_top.x, upper[0].y, upper[0].x, upper[0].y);
    for i in 1..N {
        let mid = upper[i - 1].lerp(upper[i], 0.5);
        // Tufts lean back toward the root like brushed fur
        let bulge_y = if i % 2 == 1 { -3.4 * s } else { -s };
        pb.quad_to(mid.x + 2.5 * s, mid.y + bulge_y, upper[i].x, upper[i].y);
    }
    // Bushy plush tail tip with cute soft fur-tuft flick
    pb.quad_to(tip_tuft.x, upper[N - 1].y + 2.0 * s, tip_cap.x, tip_cap.y);
    pb.quad_to(
        end.x - 15.0 * s * t,
        lower[N - 1].y - 2.0 * s,
        lower[N - 1].x,
        lower[N - 1].y,
    );
    for i in (0..N - 1).rev() {
        let mid = lower[i + 1].lerp(lower[i], 0.5);
        pb.quad_to(mid.x, mid.y + 1.6 * s, lower[i].x, lower[i].y);
    }
    pb.quad_to(root_bot.x, lower[0].y, root_cap.x, root_cap.y);
    pb.close();

    // Soft cast shadow directly beneath the fluffy tail onto the keyboard bezel
    let mut sh_pb = PathBuilder::new();
    sh_pb.move_to(lower[0].x + 8.0 * s, lower[0].y + 1.5 * s);
    for p in &lower[1..N] {
        sh_pb.line_to(p.x, p.y + 3.8 * s);
    }
    for i in (0..N).rev() {
        sh_pb.line_to(spine[i].x, spine[i].y + 10.0 * s);
    }
    sh_pb.close();
    if let Some(sh) = sh_pb.finish() {
        fill_path(pixmap, &sh, Color::from_rgba(0.02, 0.02, 0.06, 0.30).unwrap(), aa);
    }

    // Root that visibly wraps from the cat's hip down around the keyboard edge, and an
    // upturned tip tuft past the far end, so the curtain reads as one continuous tail.
    // (the hip-to-root segment itself is drawn behind the body by `draw_privacy_tail_root`)
    let tail_col = rgb_color(pal.tail_fill, 1.0);
    if t > 0.55 {
        let k = ((t - 0.55) / 0.45).clamp(0.0, 1.0);
        let base = Vec2::new(end.x - 6.0 * s, end.y - 4.0 * s);
        let ctrl = Vec2::new(end.x - 30.0 * s * k, end.y - 6.0 * s);
        let flick_tip = Vec2::new(
            end.x - 24.0 * s * k,
            end.y - (16.0 + 22.0 * k) * s + sim.privacy_tail_ripple * 2.0 * s,
        );
        draw_fur_limb(pixmap, pal, tail_col, [base, ctrl, flick_tip], 17.0 * s, 5.0 * s * k + 1.0 * s, s, aa, bbox);
    }

    if let Some(tail_path) = pb.finish() {
        // 1. Exterior ink contour
        stroke_path(pixmap, &tail_path, pal.outline, optical_stroke(3.2, s), aa);
        // 2. Opaque fluffy tail body fill (100% covers all 68 keycaps!)
        fill_path(pixmap, &tail_path, rgb_color(pal.tail_fill, 1.0), aa);

        // 3. Optional coat stripes / bicolor plush tip on privacy tail curtain
        if matches!(
            app.marking_pattern,
            MarkingPattern::TabbyStripes | MarkingPattern::Spotted
        ) {
            for &idx in &[2usize, 5, 8] {
                if let Some(band) =
                    ellipse_path(spine[idx].x, spine[idx].y - 1.0 * s, 6.5 * s, 17.5 * s)
                {
                    fill_path(pixmap, &band, rgb_color(app.marking_color, 0.72), aa);
                }
            }
        } else if matches!(
            app.marking_pattern,
            MarkingPattern::Tuxedo | MarkingPattern::Bicolor | MarkingPattern::Mittens
        ) {
            if let Some(tip) = ellipse_path(end.x - 3.0 * s, end.y + 1.0 * s, 15.5 * s, 16.5 * s) {
                fill_path(pixmap, &tip, rgb_color(app.marking_color, 0.92), aa);
            }
        }

        // 3b. Lighter fluffy tip tuft so the curtain reads as a tail, not a cushion
        if !matches!(
            app.marking_pattern,
            MarkingPattern::Tuxedo | MarkingPattern::Bicolor | MarkingPattern::Mittens
        ) {
            if let Some(tip) = ellipse_path(end.x - 4.0 * s * t, end.y - 1.0 * s, 13.0 * s, 17.0 * s) {
                fill_path(pixmap, &tip, pal.cel_highlight_overlay, aa);
            }
        }

        // 3c. Brushed fur clumps: short curved strokes flowing from root toward the tip
        let mut fur = PathBuilder::new();
        for i in 1..N - 1 {
            let dir = Vec2::new(spine[i + 1].x - spine[i - 1].x, spine[i + 1].y - spine[i - 1].y);
            let len = (dir.x * dir.x + dir.y * dir.y).sqrt().max(1e-3);
            let (ux, uy) = (dir.x / len, dir.y / len);
            for (row, off) in [(0usize, -13.0f32), (1, 9.0)] {
                if (i + row) % 2 == 0 {
                    continue;
                }
                let base = Vec2::new(spine[i].x, spine[i].y + off * s);
                let tip_pt = Vec2::new(base.x + ux * 17.0 * s, base.y + uy * 17.0 * s + 3.0 * s);
                fur.move_to(base.x, base.y);
                fur.quad_to(
                    (base.x + tip_pt.x) * 0.5,
                    (base.y + tip_pt.y) * 0.5 - 5.0 * s,
                    tip_pt.x,
                    tip_pt.y,
                );
            }
        }
        if let Some(fp) = fur.finish() {
            let fur_col = if pal.is_dark_coat {
                let mut c = pal.rim_sep;
                c.set_alpha(c.alpha() * 0.55);
                c
            } else {
                pal.cel_shadow_overlay
            };
            stroke_path(pixmap, &fp, fur_col, optical_stroke(1.1, s), aa);
        }

        // 4. Translucent cool cel underside shadow along lower belly of fluffy tail
        let mut cel_sh = PathBuilder::new();
        cel_sh.move_to(root_cap.x - 2.0 * s, spine[0].y + 8.0 * s);
        for p in &spine[1..N] {
            cel_sh.line_to(p.x, p.y + 9.5 * s);
        }
        cel_sh.quad_to(
            tip_cap.x + 4.0 * s,
            lower[N - 1].y - 6.0 * s,
            lower[N - 1].x,
            lower[N - 1].y - 1.2 * s,
        );
        for i in (0..N - 1).rev() {
            cel_sh.line_to(lower[i].x, lower[i].y - 1.2 * s);
        }
        cel_sh.quad_to(root_bot.x, lower[0].y - 1.5 * s, root_cap.x - 2.0 * s, spine[0].y + 8.0 * s);
        cel_sh.close();
        if let Some(cs) = cel_sh.finish() {
            fill_path(pixmap, &cs, pal.cel_shadow_overlay, aa);
        }

        // 5. Delicate soft upper fur-crest sheen (low-alpha cel highlight, never harsh stripe!)
        let mut hpb = PathBuilder::new();
        hpb.move_to(crest[1].x, crest[1].y);
        for p in &crest[2..N - 1] {
            hpb.line_to(p.x, p.y);
        }
        if let Some(hp) = hpb.finish() {
            stroke_path(pixmap, &hp, pal.cel_highlight_overlay, optical_stroke(2.4, s), aa);
        }

        // 6. Luminance-guaranteed contrast rim stroke separating tail cleanly from keyboard & torso
        stroke_path(
            pixmap,
            &tail_path,
            pal.tail_curtain_rim,
            optical_stroke(1.4, s),
            aa,
        );
    }
}

/// Pass 2b (Privacy Mode): the stretch of tail running from behind the hip down to where the
/// curtain wraps the keyboard. Drawn behind the torso so it emerges naturally from the body.
#[allow(clippy::too_many_arguments)]
pub fn draw_privacy_tail_root(
    pixmap: &mut Pixmap,
    pal: &CelPalette,
    sim: &SimSnapshot,
    wf: f32,
    hf: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    let t = ((sim.tail_curl_t - 0.08) / 0.92).clamp(0.0, 1.0);
    if t <= 0.01 {
        return;
    }
    let start = project_25d(Vec3::new(124.0, 77.0, 20.0), wf, hf);
    let hip = project_25d(Vec3::new(24.0, 30.0, -6.0), wf, hf);
    let hip_ctrl = project_25d(Vec3::new(112.0 + 8.0 * (1.0 - t), 32.0, 10.0), wf, hf);
    let root_end = Vec2::new(start.x + 18.0 * s, start.y - 10.0 * s * t);
    let k = t.sqrt();
    draw_fur_limb(
        pixmap,
        pal,
        rgb_color(pal.tail_fill, 1.0),
        [hip, hip_ctrl, root_end],
        9.0 * s,
        (8.0 + 13.0 * k) * s,
        s,
        aa,
        bbox,
    );
}

/// Tapered quadratic fur limb (outline + fill) used for the privacy tail root and tip tuft.
#[allow(clippy::too_many_arguments)]
fn draw_fur_limb(
    pixmap: &mut Pixmap,
    pal: &CelPalette,
    fill: Color,
    pts: [Vec2; 3],
    w_start: f32,
    w_end: f32,
    s: f32,
    aa: bool,
    bbox: &mut BBoxAcc,
) {
    const N: usize = 10;
    let mut spine = [Vec2::default(); N];
    let mut half_w = [0.0f32; N];
    for i in 0..N {
        let u = i as f32 / (N - 1) as f32;
        spine[i] = eval_quad(pts[0], pts[1], pts[2], u);
        half_w[i] = w_start + (w_end - w_start) * u;
        bbox.include_circle(spine[i], half_w[i] + 6.0 * s);
    }
    let rib = build_tapered_ribbon(&spine, &half_w, 1, 1, true);
    if let Some(ref body) = rib.body {
        stroke_path(pixmap, body, pal.outline, optical_stroke(2.6, s), aa);
        fill_path(pixmap, body, fill, aa);
        stroke_path(pixmap, body, pal.tail_curtain_rim, optical_stroke(1.2, s), aa);
        if let Some(ref sh) = rib.shadow_strip {
            fill_path(pixmap, sh, pal.cel_shadow_overlay, aa);
        }
    }
}
