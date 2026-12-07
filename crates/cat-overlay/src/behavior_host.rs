//! Host-side glue for the living behaviors: wall clock, cursor proximity for stalking play,
//! and the tray "Behaviors" toggles.

use pet_core::{BehaviorConfig, HitRect, Vec2, WallClock};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::System::SystemInformation::{GetLocalTime, GetTickCount64};
use windows::Win32::UI::WindowsAndMessaging::{GetCursorPos, GetWindowRect};

/// Wall clock for the simulation. `wall_sec` keeps counting through sleep/lock (unlike the
/// paced simulation time), which the break reminder and unlock greeting rely on.
pub fn wall_clock() -> WallClock {
    unsafe {
        let st = GetLocalTime();
        WallClock {
            wall_sec: GetTickCount64() as f64 / 1000.0,
            local_hour: st.wHour as f32 + st.wMinute as f32 / 60.0,
            day_index: st.wYear as u32 * 372 + st.wMonth as u32 * 31 + st.wDay as u32,
        }
    }
}

/// Local calendar month `1..=12` (for seasonal accessories).
pub fn local_month() -> u8 {
    unsafe { GetLocalTime().wMonth as u8 }
}

/// Cursor position relative to the cat (canvas units, `|rel| ~ 1` at the window edge) when it
/// lingers near the cat but not over its head (head hover belongs to petting / slow blink).
pub fn cursor_near_rel(overlay_hwnd: HWND, head_rect_px: HitRect) -> Option<Vec2> {
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).ok()?;
        let mut rc = RECT::default();
        GetWindowRect(overlay_hwnd, &mut rc).ok()?;
        let w = (rc.right - rc.left).max(1) as f32;
        let h = (rc.bottom - rc.top).max(1) as f32;
        let lx = (pt.x - rc.left) as f32;
        let ly = (pt.y - rc.top) as f32;
        let hr = head_rect_px;
        if lx >= hr.x && lx <= hr.x + hr.w && ly >= hr.y && ly <= hr.y + hr.h {
            return None;
        }
        let rel = Vec2::new((lx - w * 0.5) / (w * 0.5), (ly - h * 0.55) / (h * 0.5));
        if rel.x * rel.x + rel.y * rel.y < 1.5 * 1.5 {
            Some(rel)
        } else {
            None
        }
    }
}

/// Tray menu entries: (label, current state, toggle).
pub const BEHAVIOR_ITEMS: usize = 8;

pub fn behavior_menu_items(b: &BehaviorConfig) -> [(&'static str, bool); BEHAVIOR_ITEMS] {
    [
        ("Idle Fidgets (grooming, flicks)", b.idle_fidgets),
        ("Hunting Play (stalk && pounce)", b.hunting_play),
        ("Slow Blink on Hover", b.slow_blink),
        ("Typing Reactions", b.typing_reactions),
        ("Time-of-Day Mood", b.time_of_day_mood),
        ("Greet Me on Unlock", b.greet_on_unlock),
        ("Break Reminder (every 50 min)", b.break_reminder_minutes > 0),
        ("Sounds (purr, chirp, meow)", b.sounds_enabled),
    ]
}

pub fn toggle_behavior(b: &mut BehaviorConfig, idx: usize) {
    match idx {
        0 => b.idle_fidgets = !b.idle_fidgets,
        1 => b.hunting_play = !b.hunting_play,
        2 => b.slow_blink = !b.slow_blink,
        3 => b.typing_reactions = !b.typing_reactions,
        4 => b.time_of_day_mood = !b.time_of_day_mood,
        5 => b.greet_on_unlock = !b.greet_on_unlock,
        6 => b.break_reminder_minutes = if b.break_reminder_minutes > 0 { 0 } else { 50 },
        7 => b.sounds_enabled = !b.sounds_enabled,
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_item_toggles_its_own_switch() {
        for i in 0..BEHAVIOR_ITEMS {
            let mut b = BehaviorConfig::default();
            let before = behavior_menu_items(&b);
            toggle_behavior(&mut b, i);
            let after = behavior_menu_items(&b);
            for j in 0..BEHAVIOR_ITEMS {
                assert_eq!(before[j].1 != after[j].1, i == j, "item {i} changed {j}");
            }
        }
    }
}
