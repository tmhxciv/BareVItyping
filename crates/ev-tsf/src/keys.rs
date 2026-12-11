//! Đổi phím ảo (VK) sang ký tự theo bố cục bàn phím hiện tại.

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetKeyState, GetKeyboardLayout, GetKeyboardState, ToUnicodeEx, VIRTUAL_KEY, VK_BACK,
    VK_CAPITAL, VK_CONTROL, VK_ESCAPE, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_LWIN, VK_MENU,
    VK_NUMPAD0, VK_NUMPAD9, VK_RCONTROL, VK_RMENU, VK_RSHIFT, VK_RWIN, VK_SHIFT,
};

/// Phím được phân loại cho text service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Backspace,
    Escape,
    /// Bấm riêng Shift, Ctrl, Alt, Caps Lock: không làm gì (Shift còn dùng để gõ chữ hoa giữa từ).
    Modifier,
    /// Ký tự không bao giờ thuộc về từ đang gõ (chữ số bàn phím số).
    Literal(char),
    /// Tổ hợp Ctrl/Alt/Win: không bao giờ là phím gõ chữ.
    Shortcut,
    /// Phím không sinh ký tự (mũi tên, Shift, F1...).
    Other,
}

fn down(vk: VIRTUAL_KEY) -> bool {
    (unsafe { GetKeyState(vk.0 as i32) }) < 0
}

pub fn classify(vk: u16, scan: u32) -> Key {
    let vk = VIRTUAL_KEY(vk);
    if vk == VK_BACK {
        return Key::Backspace;
    }
    if vk == VK_ESCAPE {
        return Key::Escape;
    }
    const MODIFIERS: [VIRTUAL_KEY; 11] = [
        VK_SHIFT,
        VK_LSHIFT,
        VK_RSHIFT,
        VK_CONTROL,
        VK_LCONTROL,
        VK_RCONTROL,
        VK_MENU,
        VK_LMENU,
        VK_RMENU,
        VK_CAPITAL,
        VK_LWIN,
    ];
    if MODIFIERS.contains(&vk) || vk == VK_RWIN {
        return Key::Modifier;
    }
    // AltGr = Ctrl + Alt: vẫn có thể sinh ký tự trên một số bố cục, nhưng bộ gõ không xử lý.
    if down(VK_CONTROL) || down(VK_MENU) || down(VK_LWIN) || down(VK_RWIN) {
        return Key::Shortcut;
    }
    let mut state = [0u8; 256];
    let mut buf = [0u16; 8];
    let n = unsafe {
        if GetKeyboardState(&mut state).is_err() {
            return Key::Other;
        }
        // Cờ 0x4: không làm thay đổi trạng thái phím chết của hệ thống (Windows 10 1607+).
        ToUnicodeEx(
            vk.0 as u32,
            scan,
            &state,
            &mut buf,
            0x4,
            Some(GetKeyboardLayout(0)),
        )
    };
    if n == 1 {
        if let Some(c) = char::from_u32(buf[0] as u32) {
            if !c.is_control() {
                // Bàn phím số luôn ra số, không thành dấu VNI.
                if (VK_NUMPAD0.0..=VK_NUMPAD9.0).contains(&vk.0) {
                    return Key::Literal(c);
                }
                return Key::Char(c);
            }
        }
    }
    Key::Other
}
