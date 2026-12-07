//! Overlay & helper window creation, click-through styling, and the window procedures that
//! translate Win32 messages into `PendingUiActions` for the main loop.

#[allow(unused_imports)]
use super::*;

pub(crate) fn compute_canvas_px(scale: f32, dpi: u32) -> (u32, u32) {
    let base_w = (BASE_CANVAS_W * scale).round() as i32;
    let base_h = (BASE_CANVAS_H * scale).round() as i32;
    let mut pw = ((base_w as i64 * dpi as i64 + 48) / 96).max(96) as u32;
    let mut ph = ((base_h as i64 * dpi as i64 + 48) / 96).max(80) as u32;
    let longest = pw.max(ph);
    if longest > MAX_CANVAS_EDGE_PX {
        let ratio = MAX_CANVAS_EDGE_PX as f32 / longest as f32;
        pw = ((pw as f32 * ratio).round() as u32).max(96);
        ph = ((ph as f32 * ratio).round() as u32).max(80);
    }
    (pw, ph)
}

pub(crate) fn apply_click_through_style(hwnd: HWND, locked: bool) {
    CLICK_THROUGH_LOCKED.with(|c| *c.borrow_mut() = locked);
    unsafe {
        let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let next = if locked {
            cur | WS_EX_LAYERED.0 | WS_EX_TRANSPARENT.0
        } else {
            (cur | WS_EX_LAYERED.0) & !WS_EX_TRANSPARENT.0
        };
        if next != cur {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next as isize);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

pub(crate) fn create_overlay_window(hinst: HINSTANCE, click_through: bool) -> Result<HWND, String> {
    unsafe {
        let class_name = w!("DesktopCatOverlay25D");
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(overlay_wndproc),
            hInstance: hinst,
            hCursor: LoadCursorW(None, IDC_ARROW).unwrap_or_default(),
            lpszClassName: class_name,
            ..Default::default()
        };
        let _ = RegisterClassExW(&wc);

        let mut ex = WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW;
        if click_through {
            ex |= WS_EX_TRANSPARENT;
        }
        CreateWindowExW(
            ex,
            class_name,
            w!("Desktop Cat Companion"),
            WS_POPUP,
            0,
            0,
            360,
            300,
            None,
            None,
            hinst,
            None,
        )
        .map_err(|e| format!("create overlay hwnd: {e}"))
    }
}

pub(crate) unsafe extern "system" fn win_event_cb(
    _hook: HWINEVENTHOOK,
    _event: u32,
    _hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    GLOBAL_FG_DIRTY.store(true, Ordering::Release);
}

pub(crate) unsafe extern "system" fn helper_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let tb_msg = TASKBAR_MSG_ID.with(|m| *m.borrow());
    if tb_msg != 0 && msg == tb_msg {
        UI_ACTIONS.with(|a| a.borrow_mut().taskbar_recreated = true);
        return LRESULT(0);
    }

    match msg {
        WM_APP_TRAY => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                UI_ACTIONS.with(|a| a.borrow_mut().open_context_menu = true);
            }
            LRESULT(0)
        }
        WM_APP_SUMMON_ESCAPE => {
            UI_ACTIONS.with(|a| a.borrow_mut().summon_escape = true);
            LRESULT(0)
        }
        WM_HOTKEY => {
            match wparam.0 as i32 {
                HOTKEY_ID_CLICK_THROUGH => UI_ACTIONS.with(|a| a.borrow_mut().toggle_lock = true),
                HOTKEY_ID_PRIVACY => UI_ACTIONS.with(|a| a.borrow_mut().toggle_privacy = true),
                HOTKEY_ID_DESIGNER => UI_ACTIONS.with(|a| a.borrow_mut().open_designer = true),
                _ => {}
            }
            LRESULT(0)
        }
        WM_WTSSESSION_CHANGE => {
            let state = wparam.0 as u32;
            if state == WTS_SESSION_LOCK {
                UI_ACTIONS.with(|a| a.borrow_mut().session_locked = Some(true));
            } else if state == WTS_SESSION_UNLOCK {
                UI_ACTIONS.with(|a| a.borrow_mut().session_locked = Some(false));
            }
            LRESULT(0)
        }
        WM_POWERBROADCAST => {
            let ev = wparam.0 as u32;
            if ev == PBT_APMSUSPEND {
                UI_ACTIONS.with(|a| a.borrow_mut().display_off = Some(true));
            } else if ev == PBT_APMRESUMEAUTOMATIC {
                UI_ACTIONS.with(|a| a.borrow_mut().display_off = Some(false));
            } else if ev == PBT_POWERSETTINGCHANGE && lparam.0 != 0 {
                let ps = &*(lparam.0 as *const POWERBROADCAST_SETTING);
                if ps.PowerSetting == GUID_CONSOLE_DISPLAY_STATE && ps.DataLength >= 4 {
                    let val = *(ps.Data.as_ptr() as *const u32);
                    UI_ACTIONS.with(|a| a.borrow_mut().display_off = Some(val == 0));
                }
            }
            LRESULT(1)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub(crate) unsafe extern "system" fn overlay_wndproc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_LBUTTONDOWN => {
            if CLICK_THROUGH_LOCKED.with(|c| *c.borrow()) {
                return LRESULT(0);
            }
            let mut rc = RECT::default();
            let mut pt = POINT::default();
            if GetWindowRect(hwnd, &mut rc).is_ok() && GetCursorPos(&mut pt).is_ok() {
                let w = (rc.right - rc.left).max(1);
                let h = (rc.bottom - rc.top).max(1);
                let gu = ((pt.x - rc.left) as f32 / w as f32).clamp(0.0, 1.0);
                let gv = ((pt.y - rc.top) as f32 / h as f32).clamp(0.0, 1.0);
                DRAG_STATE.with(|d| {
                    let mut d = d.borrow_mut();
                    d.active = true;
                    d.grab_u = gu;
                    d.grab_v = gv;
                    d.win_w = w;
                    d.win_h = h;
                });
                let _ = SetCapture(hwnd);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let dragging = DRAG_STATE.with(|d| d.borrow().active);
            if dragging {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt).is_ok() {
                    let (nx, ny) = DRAG_STATE.with(|d| {
                        let d = d.borrow();
                        let nx = pt.x - (d.grab_u * d.win_w as f32).round() as i32;
                        let ny = pt.y - (d.grab_v * d.win_h as f32).round() as i32;
                        (nx, ny)
                    });
                    // Position-only move via SetWindowPos -> zero bitmap re-upload at 1000 Hz!
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        nx,
                        ny,
                        0,
                        0,
                        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                    UI_ACTIONS.with(|a| a.borrow_mut().current_pos = Some((nx, ny)));
                }
            } else if !CLICK_THROUGH_LOCKED.with(|c| *c.borrow()) {
                // Re-arm TME_LEAVE when hover enters
                let armed = TRACKING_LEAVE.with(|t| {
                    let mut t = t.borrow_mut();
                    let was = *t;
                    *t = true;
                    was
                });
                if !armed {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    let _ = TrackMouseEvent(&mut tme);
                }
                let lx = (lparam.0 & 0xFFFF) as i16 as f32;
                let ly = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
                let in_head = HEAD_RECT_PX.with(|r| r.borrow().contains(lx, ly));
                let cursor_id = if in_head { IDC_HAND } else { IDC_ARROW };
                if let Ok(cur) = LoadCursorW(None, cursor_id) {
                    let _ = SetCursor(cur);
                }
                UI_ACTIONS.with(|a| a.borrow_mut().hover_point_px = Some((lx, ly)));
            }
            LRESULT(0)
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED | WM_CANCELMODE => {
            let was_dragging = DRAG_STATE.with(|d| {
                let mut d = d.borrow_mut();
                let was = d.active;
                d.active = false;
                was
            });
            if was_dragging {
                let _ = ReleaseCapture();
                UI_ACTIONS.with(|a| a.borrow_mut().drag_finished = true);
            }
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            TRACKING_LEAVE.with(|t| *t.borrow_mut() = false);
            UI_ACTIONS.with(|a| a.borrow_mut().pointer_left = true);
            LRESULT(0)
        }
        WM_RBUTTONUP => {
            if !CLICK_THROUGH_LOCKED.with(|c| *c.borrow()) {
                UI_ACTIONS.with(|a| a.borrow_mut().open_context_menu = true);
            }
            LRESULT(0)
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            let suggested = if lparam.0 != 0 {
                *(lparam.0 as *const RECT)
            } else {
                RECT::default()
            };
            UI_ACTIONS.with(|a| a.borrow_mut().dpi_changed = Some((new_dpi, suggested)));
            LRESULT(0)
        }
        WM_DISPLAYCHANGE => {
            UI_ACTIONS.with(|a| a.borrow_mut().display_changed = true);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
