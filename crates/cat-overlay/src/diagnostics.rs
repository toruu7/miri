//! Diagnostics snapshot assembly and tray tooltip status.

#[allow(unused_imports)]
use super::*;

pub(crate) fn update_tray_status(shell: &HelperShell, cfg: &pet_core::Config, sim: &PetSim) {
    let lock = if cfg.effective_click_through() {
        "Locked"
    } else {
        "Unlocked"
    };
    let priv_s = if sim.is_privacy_active() {
        " | Privacy ON"
    } else {
        ""
    };
    shell.update_tooltip(&format!("Desktop Cat ({lock}{priv_s})"));
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn build_diagnostics(
    sim: &PetSim,
    renderer: &Renderer,
    store: &ConfigStore,
    on_battery: bool,
    dpi: u32,
    cw: u32,
    ch: u32,
    overlay_visible: bool,
    fullscreen_reason: &str,
    raw_input_registered: bool,
    raw_input_events_sec: u32,
    uipi_stale_releases: u64,
    dt_clamped_count: u64,
    render_avg_us: u32,
    dirty_rect_avg_pct: u8,
    hotkey_conflicts: &[String],
    pipe: Option<&PipeSession>,
) -> DiagnosticsSnapshot {
    let (gdi, ws_kb) = current_process_stats();
    let mut diag = DiagnosticsSnapshot {
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        target_fps: sim.pacing().target_fps(on_battery),
        on_battery,
        dpi,
        canvas_w_px: cw,
        canvas_h_px: ch,
        overlay_visible,
        click_through_effective: store.config.effective_click_through(),
        fullscreen_suppressed: !overlay_visible,
        fullscreen_reason: fullscreen_reason.to_string(),
        raw_input_registered,
        raw_input_events_sec,
        uipi_stale_releases,
        dt_clamped_count,
        gdi_objects: gdi,
        working_set_kb: ws_kb,
        render_avg_us,
        dirty_rect_avg_pct,
        sprite_cache_rebuilds: renderer.cache_rebuilds(),
        spring_nan_resets: sim.spring_nan_resets(),
        hotkey_conflicts: hotkey_conflicts.to_vec(),
        last_config_error: store.last_error.clone(),
        last_ipc_error: pipe.and_then(|p| p.last_error.lock().ok().and_then(|e| e.clone())),
        ..DiagnosticsSnapshot::default()
    };
    diag.set_state_enums(sim.pacing(), sim.privacy_source());
    diag
}
