//! Golden-image regression check + render performance budget.
//!
//! `cargo test -p pet-render --test golden` compares deterministic frames against the PNGs in
//! `tests/golden/`. After an intentional visual change, regenerate them with
//! `UPDATE_GOLDEN=1 cargo test -p pet-render --test golden` and review the diff images written to
//! `target/golden-diff/` before committing.

use pet_core::{
    builtin_presets, Accessory, CatProfile, Config, PetSim, PhysicalKey, PoseOverride, Rgb8,
    SimSnapshot,
};
use pet_render::{RenderOptions, Renderer};
use std::path::{Path, PathBuf};

const W: u32 = 540;
const H: u32 = 450;
/// A pixel "differs" when any channel moves by more than this (absorbs float/AA noise across
/// CPUs and platforms).
const CHANNEL_TOL: u8 = 24;
/// Fraction of differing pixels tolerated per frame.
const MAX_DIFF_FRACTION: f64 = 0.004;

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
}

fn diff_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/golden-diff")
}

fn run(sim: &mut PetSim, steps: usize, dt: f32) {
    for _ in 0..steps {
        sim.step(dt);
    }
}

fn frames() -> Vec<(&'static str, CatProfile, SimSnapshot, RenderOptions)> {
    let presets = builtin_presets();
    let cfg = Config::default();
    let mut out = Vec::new();

    let idle = PetSim::default();
    out.push(("idle_midnight", presets[0].clone(), idle.snapshot(), RenderOptions::default()));

    let mut typing = PetSim::default();
    for key in [PhysicalKey::F, PhysicalKey::J, PhysicalKey::D, PhysicalKey::K] {
        typing.on_key_event(key, true, &cfg);
        typing.step(0.04);
    }
    out.push(("typing_luna", presets[1].clone(), typing.snapshot(), RenderOptions::default()));

    let mut sleep = PetSim::default();
    run(&mut sleep, 40 * 12, 1.0 / 12.0);
    out.push(("loaf_sleep_mochi", presets[2].clone(), sleep.snapshot(), RenderOptions::default()));

    let mut privacy = PetSim::default();
    privacy.set_pose_override(PoseOverride::PrivacyCurl);
    run(&mut privacy, 90, 1.0 / 60.0);
    out.push(("privacy_siamese", presets[5].clone(), privacy.snapshot(), RenderOptions::default()));

    let mut greet = PetSim::default();
    greet.set_pose_override(PoseOverride::Greeting);
    run(&mut greet, 30, 1.0 / 60.0);
    let mut party = presets[3].clone();
    party.appearance.accessory = Accessory::PartyHat;
    party.appearance.accessory_color = Rgb8::from_hex(0x4F8EF7);
    out.push(("greeting_party_hat", party, greet.snapshot(), RenderOptions::default()));

    let mut stalk = PetSim::default();
    stalk.set_pose_override(PoseOverride::Stalking);
    run(&mut stalk, 90, 1.0 / 60.0);
    let mut witch = presets[8].clone();
    witch.appearance.accessory = Accessory::Seasonal;
    witch.appearance.accessory_color = Rgb8::from_hex(0x6B3FA0);
    out.push((
        "stalk_seasonal_october",
        witch,
        stalk.snapshot(),
        RenderOptions { month: 10, ..RenderOptions::default() },
    ));
    out
}

fn unpremultiply(premul: &[u8]) -> Vec<u8> {
    let mut out = premul.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let a = px[3];
        if a == 0 {
            px.fill(0);
        } else if a < 255 {
            let af = a as f32 / 255.0;
            for c in &mut px[..3] {
                *c = (*c as f32 / af).round().min(255.0) as u8;
            }
        }
    }
    out
}

fn write_png(path: &Path, rgba: &[u8]) {
    let file = std::fs::File::create(path).expect("create png");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), W, H);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.set_compression(png::Compression::Best);
    enc.write_header().unwrap().write_image_data(rgba).unwrap();
}

fn read_png(path: &Path) -> Option<Vec<u8>> {
    let dec = png::Decoder::new(std::fs::File::open(path).ok()?);
    let mut reader = dec.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.width != W || info.height != H || info.color_type != png::ColorType::Rgba {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(buf)
}

#[test]
fn golden_frames_match() {
    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    let mut renderer = Renderer::new(W, H);
    let mut failures = Vec::new();
    for (name, profile, snap, opts) in frames() {
        renderer.render(&profile, &snap, opts);
        let actual = unpremultiply(renderer.rgba_bytes());
        let path = golden_dir().join(format!("{name}.png"));
        if update {
            std::fs::create_dir_all(golden_dir()).unwrap();
            write_png(&path, &actual);
            continue;
        }
        let Some(expected) = read_png(&path) else {
            failures.push(format!("{name}: missing golden (run with UPDATE_GOLDEN=1)"));
            continue;
        };
        let mut diff_px = 0usize;
        let mut heat = vec![0u8; actual.len()];
        let pairs = actual.as_chunks::<4>().0.iter().zip(expected.as_chunks::<4>().0);
        for (i, (a, e)) in pairs.enumerate() {
            let d = a.iter().zip(e).map(|(x, y)| x.abs_diff(*y)).max().unwrap_or(0);
            if d > CHANNEL_TOL {
                diff_px += 1;
                heat[i * 4..i * 4 + 4].copy_from_slice(&[255, 0, 64, 255]);
            } else {
                heat[i * 4..i * 4 + 4].copy_from_slice(&[e[0] / 3, e[1] / 3, e[2] / 3, 255]);
            }
        }
        let frac = diff_px as f64 / (W * H) as f64;
        if frac > MAX_DIFF_FRACTION {
            let _ = std::fs::create_dir_all(diff_dir());
            write_png(&diff_dir().join(format!("{name}_actual.png")), &actual);
            write_png(&diff_dir().join(format!("{name}_diff.png")), &heat);
            failures.push(format!("{name}: {:.3}% pixels differ", frac * 100.0));
        }
    }
    assert!(failures.is_empty(), "golden mismatches:\n{}", failures.join("\n"));
}

/// Render-cost budget. Run in release: `cargo test --release -p pet-render --test golden -- --ignored`
#[test]
#[ignore]
fn render_budget_typing_frame() {
    let presets = builtin_presets();
    let cfg = Config { showcase_mode: true, show_floating_popups: true, ..Config::default() };
    let mut sim = PetSim::default();
    let mut renderer = Renderer::new(W, H);
    let keys = [PhysicalKey::F, PhysicalKey::J, PhysicalKey::D, PhysicalKey::K, PhysicalKey::Space];
    // Warm caches
    for _ in 0..30 {
        sim.step(1.0 / 60.0);
        renderer.render(&presets[0], &sim.snapshot(), RenderOptions::default());
    }
    let frames = 600;
    let t0 = std::time::Instant::now();
    for i in 0..frames {
        let k = keys[i % keys.len()];
        sim.on_key_event(k, i % 2 == 0, &cfg);
        sim.step(1.0 / 60.0);
        renderer.render(&presets[0], &sim.snapshot(), RenderOptions::default());
    }
    let per_frame_ms = t0.elapsed().as_secs_f64() * 1000.0 / frames as f64;
    println!("average render: {per_frame_ms:.3} ms/frame at {W}x{H}");
    let budget_ms = if cfg!(debug_assertions) { 60.0 } else { 6.0 };
    assert!(per_frame_ms < budget_ms, "{per_frame_ms:.3} ms/frame exceeds {budget_ms} ms budget");
}
