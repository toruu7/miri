use crate::geom::{ellipse_path, fill_path_xf, optical_stroke, stroke_path_xf};
use crate::palette::{rgb_color, CelPalette};
use pet_core::{Accessory, Rgb8};
use tiny_skia::{Color, Path, PathBuilder, Pixmap, Transform};

/// Draw a wearable in head-local space (`head_mat`): hats and bows sit between the ears,
/// collars and scarves wrap just under the chin. Head-local units: head half-width ~39.5,
/// crown ~-32, ear tips ~(+-28, -45), chin ~+32 (all multiplied by `s`).
#[allow(clippy::too_many_arguments)]
pub fn draw_accessory(
    pixmap: &mut Pixmap,
    pal: &CelPalette,
    item: Accessory,
    color: Rgb8,
    head_mat: Transform,
    s: f32,
    sleep_t: f32,
    aa: bool,
) {
    let main = rgb_color(color, 1.0);
    let dark = rgb_color(color.scale(0.68), 1.0);
    let light = rgb_color(color.lerp(Rgb8::new(255, 255, 255), 0.45), 1.0);
    let ink = pal.outline;
    let line = optical_stroke(1.2, s);
    let p = |x: f32, y: f32| (x * s, y * s);

    let fill = |pm: &mut Pixmap, path: &Path, c: Color| fill_path_xf(pm, path, c, head_mat, None, aa);
    let outline = |pm: &mut Pixmap, path: &Path| stroke_path_xf(pm, path, ink, line, head_mat, None, aa);

    match item {
        Accessory::None | Accessory::Seasonal | Accessory::Unknown => {}
        Accessory::Bow => {
            // Bow tied at the base of the viewer-right ear
            let (cx, cy) = p(21.0, -29.0);
            for side in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy);
                pb.quad_to(cx + side * 9.0 * s, cy - 10.0 * s, cx + side * 13.0 * s, cy - 2.0 * s);
                pb.quad_to(cx + side * 11.0 * s, cy + 7.0 * s, cx, cy);
                pb.close();
                if let Some(loop_p) = pb.finish() {
                    fill(pixmap, &loop_p, main);
                    outline(pixmap, &loop_p);
                }
            }
            for side in [-1.0f32, 1.0] {
                let mut pb = PathBuilder::new();
                pb.move_to(cx, cy + 1.0 * s);
                pb.line_to(cx + side * 5.0 * s, cy + 10.0 * s);
                pb.line_to(cx + side * 1.5 * s, cy + 9.0 * s);
                pb.close();
                if let Some(t) = pb.finish() {
                    fill(pixmap, &t, dark);
                }
            }
            if let Some(knot) = ellipse_path(cx, cy, 3.4 * s, 3.0 * s) {
                fill(pixmap, &knot, dark);
                outline(pixmap, &knot);
            }
        }
        Accessory::BellCollar | Accessory::Scarf => {
            let scarf = item == Accessory::Scarf;
            let w = if scarf { 7.5 } else { 4.2 };
            let mut band = PathBuilder::new();
            band.move_to(-25.0 * s, 23.0 * s);
            band.quad_to(0.0, 38.0 * s, 25.0 * s, 23.0 * s);
            band.line_to(25.0 * s, (23.0 + w) * s);
            band.quad_to(0.0, (38.0 + w) * s, -25.0 * s, (23.0 + w) * s);
            band.close();
            if let Some(b) = band.finish() {
                fill(pixmap, &b, main);
                outline(pixmap, &b);
            }
            if scarf {
                // Knitted stripes + hanging tail
                let mut st = PathBuilder::new();
                for x in [-16.0f32, -6.0, 4.0, 14.0] {
                    let y = 23.0 + 15.0 * (1.0 - (x / 25.0).powi(2));
                    st.move_to(x * s, (y - 0.5) * s);
                    st.line_to((x + 1.5) * s, (y + w - 1.0) * s);
                }
                if let Some(sp) = st.finish() {
                    stroke_path_xf(pixmap, &sp, light, optical_stroke(1.4, s), head_mat, None, aa);
                }
                let mut tail = PathBuilder::new();
                tail.move_to(8.0 * s, 33.0 * s);
                tail.line_to(15.0 * s, 33.0 * s);
                tail.line_to(19.0 * s, (52.0 - sleep_t * 6.0) * s);
                tail.line_to(11.0 * s, (53.0 - sleep_t * 6.0) * s);
                tail.close();
                if let Some(t) = tail.finish() {
                    fill(pixmap, &t, dark);
                    outline(pixmap, &t);
                }
            } else if let Some(bell) = ellipse_path(0.0, 35.5 * s, 4.4 * s, 4.2 * s) {
                fill(pixmap, &bell, rgb_color(Rgb8::from_hex(0xF2C14E), 1.0));
                outline(pixmap, &bell);
                let mut slit = PathBuilder::new();
                slit.move_to(0.0, 36.2 * s);
                slit.line_to(0.0, 39.2 * s);
                if let Some(sp) = slit.finish() {
                    stroke_path_xf(pixmap, &sp, ink, line, head_mat, None, aa);
                }
                if let Some(hi) = ellipse_path(-1.4 * s, 34.2 * s, 1.1 * s, 1.0 * s) {
                    fill(pixmap, &hi, Color::from_rgba(1.0, 1.0, 1.0, 0.8).unwrap());
                }
            }
        }
        Accessory::Beanie => {
            let mut dome = PathBuilder::new();
            dome.move_to(-31.0 * s, -17.0 * s);
            dome.cubic_to(-31.0 * s, -46.0 * s, 31.0 * s, -46.0 * s, 31.0 * s, -17.0 * s);
            dome.close();
            if let Some(d) = dome.finish() {
                fill(pixmap, &d, main);
                outline(pixmap, &d);
            }
            let mut ribs = PathBuilder::new();
            for x in [-18.0f32, -6.0, 6.0, 18.0] {
                ribs.move_to(x * s, -20.0 * s);
                ribs.quad_to(x * 0.9 * s, -32.0 * s, x * 0.55 * s, -38.0 * s);
            }
            if let Some(r) = ribs.finish() {
                stroke_path_xf(pixmap, &r, dark, optical_stroke(1.0, s), head_mat, None, aa);
            }
            if let Some(brim) = crate::geom::rounded_rect(-33.0 * s, -21.0 * s, 66.0 * s, 8.5 * s, 4.0 * s) {
                fill(pixmap, &brim, light);
                outline(pixmap, &brim);
            }
            if let Some(pom) = ellipse_path(0.0, -42.0 * s, 6.5 * s, 6.0 * s) {
                fill(pixmap, &pom, light);
                outline(pixmap, &pom);
            }
        }
        Accessory::PartyHat => {
            let mut cone = PathBuilder::new();
            cone.move_to(-12.0 * s, -28.0 * s);
            cone.line_to(4.0 * s, -64.0 * s);
            cone.line_to(14.0 * s, -27.0 * s);
            cone.quad_to(1.0 * s, -24.0 * s, -12.0 * s, -28.0 * s);
            cone.close();
            if let Some(c) = cone.finish() {
                fill(pixmap, &c, main);
                let mut stripes = PathBuilder::new();
                for (y, hw) in [(-36.0f32, 8.0f32), (-47.0, 5.2), (-56.0, 2.8)] {
                    stripes.move_to((2.0 - hw) * s, y * s);
                    stripes.line_to((4.0 + hw) * s, (y + 1.5) * s);
                }
                if let Some(sp) = stripes.finish() {
                    stroke_path_xf(pixmap, &sp, light, optical_stroke(2.2, s), head_mat, None, aa);
                }
                outline(pixmap, &c);
            }
            if let Some(pom) = ellipse_path(4.0 * s, -65.0 * s, 4.0 * s, 4.0 * s) {
                fill(pixmap, &pom, rgb_color(Rgb8::from_hex(0xF7D154), 1.0));
                outline(pixmap, &pom);
            }
        }
        Accessory::WitchHat => {
            if let Some(brim) = ellipse_path(0.0, -27.0 * s, 33.0 * s, 6.5 * s) {
                fill(pixmap, &brim, main);
                outline(pixmap, &brim);
            }
            let mut cone = PathBuilder::new();
            cone.move_to(-15.0 * s, -28.0 * s);
            cone.quad_to(-6.0 * s, -52.0 * s, 4.0 * s, -66.0 * s);
            cone.quad_to(10.0 * s, -70.0 * s, 16.0 * s, -64.0 * s);
            cone.quad_to(9.0 * s, -50.0 * s, 15.0 * s, -28.0 * s);
            cone.close();
            if let Some(c) = cone.finish() {
                fill(pixmap, &c, main);
                outline(pixmap, &c);
            }
            if let Some(band) = crate::geom::rounded_rect(-14.5 * s, -35.0 * s, 29.0 * s, 5.5 * s, 1.5 * s) {
                fill(pixmap, &band, rgb_color(Rgb8::from_hex(0xF2A33A), 1.0));
            }
        }
        Accessory::FlowerCrown => {
            let mut vine = PathBuilder::new();
            vine.move_to(-30.0 * s, -20.0 * s);
            vine.quad_to(0.0, -40.0 * s, 30.0 * s, -20.0 * s);
            if let Some(v) = vine.finish() {
                stroke_path_xf(
                    pixmap,
                    &v,
                    rgb_color(Rgb8::from_hex(0x5DAE5B), 1.0),
                    optical_stroke(2.0, s),
                    head_mat,
                    None,
                    aa,
                );
            }
            let petals = [main, rgb_color(Rgb8::from_hex(0xF7A8C8), 1.0), light];
            for (i, u) in [-0.8f32, -0.4, 0.0, 0.4, 0.8].into_iter().enumerate() {
                let x = u * 30.0;
                let y = -20.0 - 10.0 * (1.0 - u * u) * 1.0 - 0.0;
                let col = petals[i % petals.len()];
                for k in 0..5 {
                    let a = k as f32 / 5.0 * std::f32::consts::TAU;
                    if let Some(pt) =
                        ellipse_path((x + a.cos() * 3.0) * s, (y + a.sin() * 3.0) * s, 2.6 * s, 2.6 * s)
                    {
                        fill(pixmap, &pt, col);
                    }
                }
                if let Some(c) = ellipse_path(x * s, y * s, 1.8 * s, 1.8 * s) {
                    fill(pixmap, &c, rgb_color(Rgb8::from_hex(0xF7D154), 1.0));
                }
            }
        }
    }
}
