//! Renders the frames used for the README screenshots.
//!
//! `cargo run -p pet-render --example screenshots --release -- <out_dir>`
//! (defaults to `target/screenshots`). Frames are transparent 540x450 PNGs.

use pet_core::{
    builtin_presets, Accessory, BehaviorConfig, CatProfile, Config, PetSim, PhysicalKey,
    PoseOverride, Rgb8, SimSnapshot, Vec2, WallClock,
};
use pet_render::{RenderOptions, Renderer};
use std::path::{Path, PathBuf};

const W: u32 = 540;
const H: u32 = 450;

fn save(dir: &Path, name: &str, premul: &[u8]) {
    let mut px = premul.to_vec();
    for p in px.as_chunks_mut::<4>().0 {
        let a = p[3];
        if a == 0 {
            p.fill(0);
        } else if a < 255 {
            let af = a as f32 / 255.0;
            for c in &mut p[..3] {
                *c = (*c as f32 / af).round().min(255.0) as u8;
            }
        }
    }
    let file = std::fs::File::create(dir.join(format!("{name}.png"))).unwrap();
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W, H);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().unwrap().write_image_data(&px).unwrap();
}

fn posed(pose: PoseOverride, steps: usize) -> SimSnapshot {
    let mut sim = PetSim::default();
    sim.set_pose_override(pose);
    for _ in 0..steps {
        sim.step(1.0 / 60.0);
    }
    sim.snapshot()
}

fn wearing(p: &CatProfile, item: Accessory, color: u32) -> CatProfile {
    let mut p = p.clone();
    p.appearance.accessory = item;
    p.appearance.accessory_color = Rgb8::from_hex(color);
    p
}

fn main() {
    let dir: PathBuf = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/screenshots"));
    std::fs::create_dir_all(&dir).unwrap();
    let presets = builtin_presets();
    let cfg = Config::default();
    let mut r = Renderer::new(W, H);
    let mut shot = |name: &str, p: &CatProfile, s: &SimSnapshot, month: u8| {
        r.render(p, s, RenderOptions { month, ..RenderOptions::default() });
        save(&dir, name, r.rgba_bytes());
    };

    // --- Living behaviors ---
    // Grooming (wait for the idle fidget to reach the lick)
    let mut g = PetSim::default();
    'groom: for _ in 0..12 {
        g.on_key_event(PhysicalKey::F, true, &cfg);
        g.on_key_event(PhysicalKey::F, false, &cfg);
        for _ in 0..(13 * 30) {
            g.step(1.0 / 30.0);
            let s = g.snapshot();
            if s.groom_t > 0.97 && s.lick_t > 0.6 {
                break 'groom;
            }
        }
    }
    shot("b_groom", &presets[8], &g.snapshot(), 0);

    // Hunting pupils from fast cursor sweeps
    let mut h = PetSim::default();
    for i in 0..14 {
        let dir = if i % 2 == 0 { 1 } else { -1 };
        h.on_mouse_input(dir * 140, 30, None, false, None, false, 0, Some(Vec2::new(0.55, -0.35)));
        h.step(1.0 / 60.0);
    }
    shot("b_hunt", &presets[12], &h.snapshot(), 0);

    shot("b_stalk", &presets[3], &posed(PoseOverride::Stalking, 90), 0);
    let mut sb = PetSim::default();
    sb.set_pose_override(PoseOverride::SlowBlink);
    for _ in 0..240 {
        sb.step(1.0 / 60.0);
        if sb.snapshot().eyelid_close > 0.92 {
            break;
        }
    }
    shot("b_slowblink", &presets[10], &sb.snapshot(), 0);
    shot(
        "b_greet",
        &wearing(&presets[6], Accessory::PartyHat, 0x4F8EF7),
        &posed(PoseOverride::Greeting, 30),
        0,
    );

    let mut b = PetSim::default();
    b.set_behaviors(&BehaviorConfig { break_reminder_minutes: 1, ..BehaviorConfig::default() });
    for i in 0..70 {
        b.set_clock(WallClock { wall_sec: i as f64, local_hour: 15.0, day_index: 1 });
        b.on_key_event(PhysicalKey::J, true, &cfg);
        b.on_key_event(PhysicalKey::J, false, &cfg);
        b.step(1.0 / 60.0);
    }
    for _ in 0..40 {
        b.step(1.0 / 60.0);
    }
    shot("b_break", &presets[1], &b.snapshot(), 0);

    let mut loaf = PetSim::default();
    for _ in 0..(40 * 12) {
        loaf.step(1.0 / 12.0);
    }
    shot("b_loaf", &presets[9], &loaf.snapshot(), 0);

    // --- Accessories ---
    let idle = PetSim::default().snapshot();
    shot("a_bow", &wearing(&presets[14], Accessory::Bow, 0xE85D8A), &idle, 0);
    shot("a_bell", &wearing(&presets[8], Accessory::BellCollar, 0x3F7FD9), &idle, 0);
    shot("a_scarf", &wearing(&presets[5], Accessory::Scarf, 0x2E8B6E), &idle, 0);
    shot("a_beanie", &wearing(&presets[9], Accessory::Beanie, 0xC0392B), &idle, 0);
    shot("a_witch", &wearing(&presets[0], Accessory::Seasonal, 0x7A4FC4), &idle, 10);
    shot("a_crown", &wearing(&presets[6], Accessory::FlowerCrown, 0xF2F2F2), &idle, 0);
    println!("wrote screenshots to {}", dir.display());
}
