//! Ô chữ nhỏ hiện chừng một giây gần con trỏ, báo vừa chuyển sang tiếng Việt hay tiếng Anh.

use crate::globals;
use std::cell::{Cell, RefCell};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BeginPaint, ClientToScreen, CreateFontW, CreateRoundRectRgn, CreateSolidBrush, DeleteObject,
    DrawTextW, EndPaint, FillRect, GetMonitorInfoW, MonitorFromPoint, SelectObject, SetBkMode,
    SetTextColor, SetWindowRgn, DT_CENTER, DT_SINGLELINE, DT_VCENTER, FW_SEMIBOLD, HGDIOBJ,
    MONITORINFO, MONITOR_DEFAULTTONEAREST, PAINTSTRUCT, TRANSPARENT,
};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetForegroundWindow, GetGUIThreadInfo,
    GetWindowRect, KillTimer, RegisterClassW, SetLayeredWindowAttributes, SetTimer, SetWindowPos,
    ShowWindow, UnregisterClassW, GUITHREADINFO, HWND_TOPMOST, LWA_ALPHA, SWP_NOACTIVATE,
    SW_SHOWNOACTIVATE, WM_DESTROY, WM_PAINT, WM_TIMER, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

const CLASS: PCWSTR = w!("EVtypingOSD");
const TIMER: usize = 1;

thread_local! {
    static WINDOW: Cell<isize> = const { Cell::new(0) };
    static TEXT: RefCell<Vec<u16>> = const { RefCell::new(Vec::new()) };
    static REGISTERED: Cell<bool> = const { Cell::new(false) };
}

fn hwnd(v: isize) -> HWND {
    HWND(v as *mut _)
}

pub fn show(text: &str) {
    close_window();
    TEXT.with(|t| *t.borrow_mut() = text.encode_utf16().collect());
    unsafe {
        if !REGISTERED.get() {
            let class = WNDCLASSW {
                lpfnWndProc: Some(wndproc),
                hInstance: globals::instance(),
                lpszClassName: CLASS,
                ..Default::default()
            };
            if RegisterClassW(&class) == 0 {
                return;
            }
            REGISTERED.set(true);
        }
        let Ok(window) = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            CLASS,
            w!(""),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(globals::instance()),
            None,
        ) else {
            return;
        };
        WINDOW.set(window.0 as isize);
        let scale = |v: i32| v * GetDpiForWindow(window).max(96) as i32 / 96;
        let (w, h) = (scale(130), scale(40));
        let (x, y) = position(w, h, scale(28));
        let _ = SetLayeredWindowAttributes(window, COLORREF(0), 235, LWA_ALPHA);
        let _ = SetWindowPos(window, Some(HWND_TOPMOST), x, y, w, h, SWP_NOACTIVATE);
        let region = CreateRoundRectRgn(0, 0, w + 1, h + 1, scale(10), scale(10));
        SetWindowRgn(window, Some(region), false);
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        SetTimer(Some(window), TIMER, 1000, None);
    }
}

/// Vị trí ô chữ: ngay dưới con trỏ soạn thảo nếu biết, không thì giữa cửa sổ đang dùng.
unsafe fn position(w: i32, h: i32, gap: i32) -> (i32, i32) {
    let mut info = GUITHREADINFO {
        cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
        ..Default::default()
    };
    let (mut x, mut y);
    if GetGUIThreadInfo(GetCurrentThreadId(), &mut info).is_ok() && !info.hwndCaret.is_invalid() {
        let mut p = POINT {
            x: info.rcCaret.left,
            y: info.rcCaret.bottom,
        };
        let _ = ClientToScreen(info.hwndCaret, &mut p);
        (x, y) = (p.x, p.y + gap / 3);
    } else {
        let mut r = RECT::default();
        let _ = GetWindowRect(GetForegroundWindow(), &mut r);
        (x, y) = ((r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2);
    }
    // Giữ trong màn hình.
    let monitor = MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST);
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    if GetMonitorInfoW(monitor, &mut mi).as_bool() {
        let r = mi.rcWork;
        x = x.clamp(r.left, (r.right - w).max(r.left));
        y = y.clamp(r.top, (r.bottom - h).max(r.top));
    }
    (x, y)
}

fn close_window() {
    let v = WINDOW.replace(0);
    if v != 0 {
        unsafe {
            let _ = DestroyWindow(hwnd(v));
        }
    }
}

/// Đóng ô chữ và gỡ lớp cửa sổ (trước khi DLL có thể bị gỡ khỏi tiến trình).
pub fn close() {
    close_window();
    if REGISTERED.replace(false) {
        unsafe {
            let _ = UnregisterClassW(CLASS, Some(globals::instance()));
        }
    }
}

unsafe extern "system" fn wndproc(
    window: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    crate::guard(LRESULT(0), || unsafe {
        match msg {
            WM_PAINT => {
                paint(window);
                LRESULT(0)
            }
            WM_TIMER => {
                let _ = KillTimer(Some(window), TIMER);
                if WINDOW.get() == window.0 as isize {
                    WINDOW.set(0);
                }
                let _ = DestroyWindow(window);
                LRESULT(0)
            }
            WM_DESTROY => {
                if WINDOW.get() == window.0 as isize {
                    WINDOW.set(0);
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(window, msg, wparam, lparam),
        }
    })
}

unsafe fn paint(window: HWND) {
    let mut ps = PAINTSTRUCT::default();
    let dc = BeginPaint(window, &mut ps);
    let mut rect = RECT::default();
    let _ = windows::Win32::UI::WindowsAndMessaging::GetClientRect(window, &mut rect);
    let brush = CreateSolidBrush(COLORREF(0x00302820));
    FillRect(dc, &rect, brush);
    let height = -(rect.bottom - rect.top) * 11 / 20;
    let font = CreateFontW(
        height,
        0,
        0,
        0,
        FW_SEMIBOLD.0 as i32,
        0,
        0,
        0,
        Default::default(),
        Default::default(),
        Default::default(),
        Default::default(),
        Default::default(),
        w!("Segoe UI"),
    );
    let old = SelectObject(dc, HGDIOBJ(font.0));
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, COLORREF(0x00FFFFFF));
    TEXT.with(|t| {
        let mut text = t.borrow().clone();
        DrawTextW(
            dc,
            &mut text,
            &mut rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE,
        );
    });
    SelectObject(dc, old);
    let _ = DeleteObject(HGDIOBJ(font.0));
    let _ = DeleteObject(HGDIOBJ(brush.0));
    let _ = EndPaint(window, &ps);
}
