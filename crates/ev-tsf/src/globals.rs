//! GUID và trạng thái dùng chung của DLL.

use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use windows::core::GUID;
use windows::Win32::Foundation::HINSTANCE;

/// CLSID của text service EV-typing.
pub const CLSID_TEXT_SERVICE: GUID = GUID::from_u128(0x6887ddff_07c1_444c_bdd2_9b0c95adf68d);
/// GUID của profile bàn phím EV-typing (dưới tiếng Việt).
pub const GUID_PROFILE: GUID = GUID::from_u128(0xd27ebf84_4b50_49c1_8f7d_704480e76bda);
/// GUID của phím tắt bật/tắt tiếng Việt cho ứng dụng đang dùng.
pub const GUID_TOGGLE_KEY: GUID = GUID::from_u128(0x3b1f6a52_8c4e_4d7a_9e21_5f0c7b9d4a18);
/// Mã ngôn ngữ tiếng Việt (vi-VN).
pub const LANGID_VIETNAMESE: u16 = 0x042A;
pub const DISPLAY_NAME: &str = "EV-typing";

/// Số đối tượng COM đang sống và số lần LockServer, để trả lời DllCanUnloadNow.
pub static OBJECTS: AtomicUsize = AtomicUsize::new(0);
pub static LOCKS: AtomicUsize = AtomicUsize::new(0);

static INSTANCE: AtomicIsize = AtomicIsize::new(0);

pub fn set_instance(h: HINSTANCE) {
    INSTANCE.store(h.0 as isize, Ordering::SeqCst);
}

pub fn instance() -> HINSTANCE {
    HINSTANCE(INSTANCE.load(Ordering::SeqCst) as *mut _)
}

/// Đếm một đối tượng COM sống trong suốt vòng đời của giá trị này.
pub struct ObjectToken;

impl ObjectToken {
    pub fn new() -> Self {
        OBJECTS.fetch_add(1, Ordering::SeqCst);
        ObjectToken
    }
}

impl Drop for ObjectToken {
    fn drop(&mut self) {
        OBJECTS.fetch_sub(1, Ordering::SeqCst);
    }
}
