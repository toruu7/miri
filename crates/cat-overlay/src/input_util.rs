//! Cursor/keyboard state helpers: gaze targeting, overlay-local cursor position, physical key
//! & button polling, and localized head-scratch evaluation.

#[allow(unused_imports)]
use super::*;

pub(crate) fn compute_cursor_gaze(overlay_hwnd: HWND) -> Option<Vec2> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return None;
        }
        let mut rc = RECT::default();
        if GetWindowRect(overlay_hwnd, &mut rc).is_err() {
            return None;
        }
        let cx = (rc.left + rc.right) as f32 * 0.5;
        let cy = (rc.top + rc.bottom) as f32 * 0.36; // head center
        let nx = (pt.x as f32 - cx) / 420.0;
        let ny = (pt.y as f32 - cy) / 340.0;
        // Radial tanh preserves true gaze angle on distant diagonal multi-monitor cursors
        let r = (nx * nx + ny * ny).sqrt();
        if r < 1e-4 {
            Some(Vec2::default())
        } else {
            let scale = r.tanh() / r;
            Some(Vec2::new(nx * scale, ny * scale))
        }
    }
}

pub(crate) fn cursor_in_overlay_px(overlay_hwnd: HWND) -> Option<(f32, f32)> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_err() {
            return None;
        }
        let mut rc = RECT::default();
        if GetWindowRect(overlay_hwnd, &mut rc).is_err() {
            return None;
        }
        Some(((pt.x - rc.left) as f32, (pt.y - rc.top) as f32))
    }
}

pub(crate) fn any_mouse_button_physically_down() -> bool {
    unsafe {
        // VK_LBUTTON (0x01), VK_RBUTTON (0x02), VK_MBUTTON (0x04)
        for vk in [0x01, 0x02, 0x04] {
            if (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 {
                return true;
            }
        }
    }
    false
}

pub(crate) fn eval_head_scratch(
    hx: f32,
    hy: f32,
    dpi: u32,
    buttons_held: bool,
    cfg: &pet_core::Config,
    sim: &mut PetSim,
    was_in_head: &mut bool,
) {
    let (inside, norm_u, norm_v) = HEAD_RECT_PX.with(|r| {
        let rect = *r.borrow();
        let rx = (rect.w * 0.5).max(1.0);
        let ry = (rect.h * 0.5).max(1.0);
        let cx = rect.x + rx;
        let cy = rect.y + ry;
        let pad = if *was_in_head { 10.0 } else { 0.0 };
        let u = (hx - cx) / (rx + pad);
        let v = (hy - cy) / (ry + pad);
        // Elliptical head region avoids empty-air corner triggers above the ears
        let inside = (u * u + v * v) <= 1.0;
        let nu = ((hx - cx) / rx).clamp(-1.0, 1.0);
        let nv = ((hy - cy) / ry).clamp(-1.0, 1.0);
        (inside, nu, nv)
    });
    *was_in_head = inside;
    let scale = 96.0 / dpi.max(96) as f32;
    let pos_dip = Vec2::new(hx * scale, hy * scale);
    let _ = sim.on_head_scratch(inside, norm_u, norm_v, pos_dip, buttons_held, cfg);
}

pub(crate) fn any_common_key_physically_down() -> bool {
    unsafe {
        for vk in 0x08..=0xFE {
            if (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 {
                return true;
            }
        }
    }
    false
}
