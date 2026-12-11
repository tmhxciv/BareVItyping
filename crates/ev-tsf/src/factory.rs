//! Class factory: Windows gọi để tạo text service.

use crate::globals::LOCKS;
use crate::service::TextService;
use std::ffi::c_void;
use std::sync::atomic::Ordering;
use windows::core::{implement, IUnknown, Interface, Ref, Result, BOOL, GUID};
use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_POINTER};
use windows::Win32::System::Com::{IClassFactory, IClassFactory_Impl};
use windows::Win32::UI::TextServices::ITfTextInputProcessorEx;

#[implement(IClassFactory)]
pub struct ClassFactory;

impl IClassFactory_Impl for ClassFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<'_, IUnknown>,
        riid: *const GUID,
        ppv: *mut *mut c_void,
    ) -> Result<()> {
        crate::guard(
            Err(windows::Win32::Foundation::E_UNEXPECTED.into()),
            || unsafe {
                if ppv.is_null() || riid.is_null() {
                    return Err(E_POINTER.into());
                }
                *ppv = std::ptr::null_mut();
                if outer.is_some() {
                    return Err(CLASS_E_NOAGGREGATION.into());
                }
                let service: ITfTextInputProcessorEx = TextService::new().into();
                service.query(riid, ppv).ok()
            },
        )
    }

    fn LockServer(&self, lock: BOOL) -> Result<()> {
        if lock.as_bool() {
            LOCKS.fetch_add(1, Ordering::SeqCst);
        } else {
            LOCKS.fetch_sub(1, Ordering::SeqCst);
        }
        Ok(())
    }
}
