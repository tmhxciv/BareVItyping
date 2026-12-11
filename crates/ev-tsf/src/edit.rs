//! Edit session: mọi thao tác đọc/ghi văn bản trong TSF phải chạy bên trong một edit session.

use std::cell::RefCell;
use windows::core::{implement, Result};
use windows::Win32::UI::TextServices::{ITfEditSession, ITfEditSession_Impl};

type Job = Box<dyn FnOnce(u32) -> Result<()>>;

#[implement(ITfEditSession)]
pub struct EditSession {
    job: RefCell<Option<Job>>,
}

impl EditSession {
    pub fn new(job: impl FnOnce(u32) -> Result<()> + 'static) -> Self {
        EditSession {
            job: RefCell::new(Some(Box::new(job))),
        }
    }
}

impl ITfEditSession_Impl for EditSession_Impl {
    fn DoEditSession(&self, ec: u32) -> Result<()> {
        crate::guard(Ok(()), || match self.job.borrow_mut().take() {
            Some(job) => job(ec),
            None => Ok(()),
        })
    }
}
