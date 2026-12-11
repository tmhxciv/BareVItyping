//! DLL TSF của EV-typing: Windows nạp DLL này vào từng ứng dụng, DLL chuyển phím cho `ev-engine`
//! và ghi từ đang gõ vào ô nhập liệu bằng composition.
//!
//! Chỉ biên dịch trên Windows.
#![cfg(windows)]

mod appconfig;
mod edit;
mod factory;
mod globals;
mod keys;
mod osd;
mod register;
mod service;

use std::ffi::c_void;
use std::sync::atomic::Ordering;
use windows::core::{Interface, GUID, HRESULT};
use windows::Win32::Foundation::{
    CLASS_E_CLASSNOTAVAILABLE, E_POINTER, E_UNEXPECTED, HINSTANCE, S_FALSE, S_OK,
};
use windows::Win32::System::Com::IClassFactory;
use windows::Win32::System::SystemServices::DLL_PROCESS_ATTACH;

/// Chạy `f`, chặn mọi panic để không bao giờ làm sập ứng dụng chủ.
pub(crate) fn guard<T>(fallback: T, f: impl FnOnce() -> T) -> T {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(fallback)
}

#[no_mangle]
extern "system" fn DllMain(instance: HINSTANCE, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        globals::set_instance(instance);
    }
    1
}

#[no_mangle]
unsafe extern "system" fn DllGetClassObject(
    rclsid: *const GUID,
    riid: *const GUID,
    ppv: *mut *mut c_void,
) -> HRESULT {
    guard(E_UNEXPECTED, || unsafe {
        if rclsid.is_null() || riid.is_null() || ppv.is_null() {
            return E_POINTER;
        }
        *ppv = std::ptr::null_mut();
        if *rclsid != globals::CLSID_TEXT_SERVICE {
            return CLASS_E_CLASSNOTAVAILABLE;
        }
        let factory: IClassFactory = factory::ClassFactory.into();
        factory.query(riid, ppv)
    })
}

#[no_mangle]
extern "system" fn DllCanUnloadNow() -> HRESULT {
    if globals::OBJECTS.load(Ordering::SeqCst) == 0 && globals::LOCKS.load(Ordering::SeqCst) == 0 {
        S_OK
    } else {
        S_FALSE
    }
}

#[no_mangle]
extern "system" fn DllRegisterServer() -> HRESULT {
    guard(E_UNEXPECTED, || match register::register() {
        Ok(()) => S_OK,
        Err(e) => {
            let _ = register::unregister();
            e.code()
        }
    })
}

#[no_mangle]
extern "system" fn DllUnregisterServer() -> HRESULT {
    guard(E_UNEXPECTED, || match register::unregister() {
        Ok(()) => S_OK,
        Err(e) => e.code(),
    })
}
