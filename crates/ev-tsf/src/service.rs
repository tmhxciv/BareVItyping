//! Text service: nhận phím từ TSF, hỏi engine, ghi từ đang gõ vào ô nhập liệu bằng composition.

use crate::edit::EditSession;
use crate::globals::{method_for_profile, ObjectToken, CLSID_TEXT_SERVICE, GUID_TOGGLE_KEY};
use crate::keys::{classify, Key};
use ev_engine::{Config, Engine, InputMethod, KeyResult};
use std::cell::{Cell, RefCell};
use std::mem::ManuallyDrop;
use std::rc::Rc;
use windows::core::{implement, IUnknown, IUnknownImpl, Interface, Ref, Result, BOOL, GUID};
use windows::Win32::Foundation::{E_UNEXPECTED, LPARAM, WPARAM};
use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, VIRTUAL_KEY,
};
use windows::Win32::UI::TextServices::{
    CLSID_TF_InputProcessorProfiles, ITfActiveLanguageProfileNotifySink,
    ITfActiveLanguageProfileNotifySink_Impl, ITfComposition, ITfCompositionSink,
    ITfCompositionSink_Impl, ITfContext, ITfContextComposition, ITfDocumentMgr, ITfEditSession,
    ITfInputProcessorProfileMgr, ITfKeyEventSink, ITfKeyEventSink_Impl, ITfKeystrokeMgr, ITfRange,
    ITfSource, ITfTextInputProcessorEx, ITfTextInputProcessorEx_Impl, ITfTextInputProcessor_Impl,
    ITfThreadMgr, ITfThreadMgrEventSink, ITfThreadMgrEventSink_Impl, GUID_TFCAT_TIP_KEYBOARD,
    TF_AE_NONE, TF_ANCHOR_END, TF_DEFAULT_SELECTION, TF_ES_ASYNCDONTCARE, TF_ES_READWRITE,
    TF_ES_SYNC, TF_INPUTPROCESSORPROFILE, TF_MOD_ALT, TF_MOD_CONTROL, TF_MOD_SHIFT,
    TF_PRESERVEDKEY, TF_SELECTION, TF_SELECTIONSTYLE,
};

/// Việc cần làm với một phím.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decision {
    /// Không liên quan tới bộ gõ: để phím đi thẳng vào ứng dụng.
    Ignore,
    Type(char),
    Backspace,
    Escape,
    /// Kết thúc từ đang gõ và ghi luôn ký tự của phím (dấu cách, dấu câu...) trong cùng một lần sửa.
    CommitWith(char),
    /// Kết thúc từ đang gõ rồi gửi lại phím (Enter, Tab, mũi tên, Ctrl+...) cho ứng dụng.
    CommitAndResend,
}

type CompositionSlot = Rc<RefCell<Option<ITfComposition>>>;

#[implement(
    ITfTextInputProcessorEx,
    ITfKeyEventSink,
    ITfThreadMgrEventSink,
    ITfActiveLanguageProfileNotifySink,
    ITfCompositionSink
)]
pub struct TextService {
    _token: ObjectToken,
    thread_mgr: RefCell<Option<ITfThreadMgr>>,
    client_id: Cell<u32>,
    thread_sink_cookie: Cell<u32>,
    profile_sink_cookie: Cell<u32>,
    engine: RefCell<Engine>,
    composition: CompositionSlot,
    preserved: Cell<Option<TF_PRESERVEDKEY>>,
}

impl TextService {
    pub fn new() -> Self {
        TextService {
            _token: ObjectToken::new(),
            thread_mgr: RefCell::new(None),
            client_id: Cell::new(0),
            thread_sink_cookie: Cell::new(u32::MAX),
            profile_sink_cookie: Cell::new(u32::MAX),
            engine: RefCell::new(Engine::new(Config::default())),
            composition: Rc::new(RefCell::new(None)),
            preserved: Cell::new(None),
        }
    }

    fn decide(&self, wparam: WPARAM, lparam: LPARAM) -> Decision {
        if !crate::appconfig::enabled() {
            return Decision::Ignore;
        }
        let engine = self.engine.borrow();
        let composing = engine.is_composing();
        let scan = ((lparam.0 >> 16) & 0xff) as u32;
        match classify(wparam.0 as u16, scan) {
            Key::Char(c) if engine.is_word_key(c) => Decision::Type(c),
            Key::Backspace if composing => Decision::Backspace,
            Key::Escape if composing => Decision::Escape,
            Key::Modifier => Decision::Ignore,
            Key::Char(c) | Key::Literal(c) if composing => Decision::CommitWith(c),
            _ if composing => Decision::CommitAndResend,
            _ => Decision::Ignore,
        }
    }
}

impl TextService_Impl {
    /// Ghi `text` vào composition; `finish` = commit và kết thúc composition.
    fn show(&self, context: &ITfContext, text: String, finish: bool) -> Result<()> {
        let slot = self.composition.clone();
        let sink: ITfCompositionSink = self.to_interface();
        let ctx = context.clone();
        let session: ITfEditSession =
            EditSession::new(move |ec| write_composition(ec, &ctx, &slot, &sink, &text, finish))
                .into();
        let client = self.client_id.get();
        unsafe {
            let hr = context.RequestEditSession(client, &session, TF_ES_SYNC | TF_ES_READWRITE)?;
            if hr.is_err() {
                // Một số ứng dụng không cho edit session đồng bộ: xin chạy bất đồng bộ.
                context
                    .RequestEditSession(client, &session, TF_ES_ASYNCDONTCARE | TF_ES_READWRITE)?
                    .ok()?;
            }
        }
        Ok(())
    }

    /// Kết thúc từ đang gõ dở (Win+Space đổi bộ gõ, đổi ô nhập liệu...): ghi nốt chữ rồi đóng composition.
    fn commit_pending(&self) {
        let composition = self.composition.borrow().clone();
        if let Some(composition) = composition {
            let text = self.engine.borrow_mut().commit();
            let context = unsafe { composition.GetRange().and_then(|r| r.GetContext()) };
            if let Ok(context) = context {
                let _ = self.show(&context, text, true);
            }
        }
        self.reset_state();
    }

    /// Đăng ký phím tắt bật/tắt với TSF: TSF chuyển phím này cho bộ gõ trước cả ứng dụng.
    fn preserve_toggle_key(&self, keystrokes: &ITfKeystrokeMgr, tid: u32) {
        let key = toggle_key();
        let desc: Vec<u16> = "EV-typing: Tiếng Việt / English".encode_utf16().collect();
        unsafe {
            let _ = keystrokes.PreserveKey(tid, &GUID_TOGGLE_KEY, &key, &desc);
        }
        self.preserved.set(Some(key));
    }

    fn toggle(&self) {
        self.commit_pending();
        let on = crate::appconfig::toggle();
        let text = match (on, self.engine.borrow().config().method) {
            (false, _) => "English",
            (true, InputMethod::Vni) => "Tiếng Việt (VNI)",
            (true, InputMethod::Telex) => "Tiếng Việt (Telex)",
        };
        crate::osd::show(text);
    }

    /// Switch the engine to `method` (one of our keyboard profiles was chosen). The word being
    /// typed is committed first, since changing the config resets the engine.
    fn set_method(&self, method: InputMethod) {
        if self.engine.borrow().config().method == method {
            return;
        }
        self.commit_pending();
        let mut engine = self.engine.borrow_mut();
        let cfg = Config {
            method,
            ..engine.config()
        };
        engine.set_config(cfg);
    }

    /// Read which of our profiles is active (VNI or Telex) and use its input method.
    fn sync_profile(&self) {
        let profile = unsafe {
            CoCreateInstance::<_, ITfInputProcessorProfileMgr>(
                &CLSID_TF_InputProcessorProfiles,
                None,
                CLSCTX_INPROC_SERVER,
            )
            .and_then(|mgr| {
                let mut p = TF_INPUTPROCESSORPROFILE::default();
                mgr.GetActiveProfile(&GUID_TFCAT_TIP_KEYBOARD, &mut p)
                    .map(|_| p)
            })
        };
        if let Ok(p) = profile {
            if p.clsid == CLSID_TEXT_SERVICE {
                if let Some(method) = method_for_profile(&p.guidProfile) {
                    self.set_method(method);
                }
            }
        }
    }

    fn reset_state(&self) {
        if let Ok(mut engine) = self.engine.try_borrow_mut() {
            engine.reset();
        }
        if let Ok(mut slot) = self.composition.try_borrow_mut() {
            *slot = None;
        }
    }
}

fn toggle_key() -> TF_PRESERVEDKEY {
    let k = crate::appconfig::toggle_key();
    let mut modifiers = 0;
    if k.alt {
        modifiers |= TF_MOD_ALT;
    }
    if k.ctrl {
        modifiers |= TF_MOD_CONTROL;
    }
    if k.shift {
        modifiers |= TF_MOD_SHIFT;
    }
    TF_PRESERVEDKEY {
        uVKey: k.vk as u32,
        uModifiers: modifiers,
    }
}

/// Gửi lại phím đã bị bộ gõ giữ lại. Lúc này engine không còn từ đang gõ nên phím đi thẳng vào ứng dụng.
fn resend_key(wparam: WPARAM, lparam: LPARAM) {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if (lparam.0 >> 24) & 1 == 1 {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(wparam.0 as u16),
                wScan: ((lparam.0 >> 16) & 0xff) as u16,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    };
    unsafe {
        SendInput(&[input], std::mem::size_of::<INPUT>() as i32);
    }
}

fn selection_range(ec: u32, context: &ITfContext) -> Result<ITfRange> {
    let mut sel = [TF_SELECTION::default()];
    let mut fetched = 0u32;
    unsafe {
        context.GetSelection(ec, TF_DEFAULT_SELECTION, &mut sel, &mut fetched)?;
        let range = ManuallyDrop::take(&mut sel[0].range);
        range.ok_or_else(|| E_UNEXPECTED.into())
    }
}

fn move_caret_to_end(ec: u32, context: &ITfContext, range: &ITfRange) -> Result<()> {
    unsafe {
        let caret = range.Clone()?;
        caret.Collapse(ec, TF_ANCHOR_END)?;
        let mut sel = TF_SELECTION {
            range: ManuallyDrop::new(Some(caret)),
            style: TF_SELECTIONSTYLE {
                ase: TF_AE_NONE,
                fInterimChar: BOOL::from(false),
            },
        };
        let result = context.SetSelection(ec, std::slice::from_ref(&sel));
        ManuallyDrop::drop(&mut sel.range);
        result
    }
}

fn write_composition(
    ec: u32,
    context: &ITfContext,
    slot: &CompositionSlot,
    sink: &ITfCompositionSink,
    text: &str,
    finish: bool,
) -> Result<()> {
    let mut slot = slot.borrow_mut();
    if slot.is_none() {
        if text.is_empty() {
            return Ok(());
        }
        let range = selection_range(ec, context)?;
        let cc: ITfContextComposition = context.cast()?;
        *slot = Some(unsafe { cc.StartComposition(ec, &range, sink)? });
    }
    let Some(composition) = slot.as_ref() else {
        return Ok(());
    };
    unsafe {
        let range = composition.GetRange()?;
        let wide: Vec<u16> = text.encode_utf16().collect();
        range.SetText(ec, 0, &wide)?;
        move_caret_to_end(ec, context, &range)?;
        if finish || text.is_empty() {
            composition.EndComposition(ec)?;
            *slot = None;
        }
    }
    Ok(())
}

impl ITfTextInputProcessor_Impl for TextService_Impl {
    fn Activate(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32) -> Result<()> {
        crate::guard(Err(E_UNEXPECTED.into()), || {
            let thread_mgr = ptim.ok()?.clone();
            self.client_id.set(tid);
            crate::appconfig::refresh();
            unsafe {
                let keystrokes: ITfKeystrokeMgr = thread_mgr.cast()?;
                let key_sink: ITfKeyEventSink = self.to_interface();
                keystrokes.AdviseKeyEventSink(tid, &key_sink, true)?;
                self.preserve_toggle_key(&keystrokes, tid);

                let source: ITfSource = thread_mgr.cast()?;
                let thread_sink: IUnknown = self.to_interface::<ITfThreadMgrEventSink>().cast()?;
                let cookie = source.AdviseSink(&ITfThreadMgrEventSink::IID, &thread_sink)?;
                self.thread_sink_cookie.set(cookie);

                // Switching between our two profiles (VNI <-> Telex) does not deactivate the
                // text service, so listen for profile changes.
                let profile_sink: IUnknown = self
                    .to_interface::<ITfActiveLanguageProfileNotifySink>()
                    .cast()?;
                if let Ok(cookie) =
                    source.AdviseSink(&ITfActiveLanguageProfileNotifySink::IID, &profile_sink)
                {
                    self.profile_sink_cookie.set(cookie);
                }
            }
            *self.thread_mgr.borrow_mut() = Some(thread_mgr);
            self.sync_profile();
            Ok(())
        })
    }

    fn Deactivate(&self) -> Result<()> {
        crate::guard(Ok(()), || {
            self.commit_pending();
            if let Some(thread_mgr) = self.thread_mgr.borrow_mut().take() {
                unsafe {
                    if let Ok(keystrokes) = thread_mgr.cast::<ITfKeystrokeMgr>() {
                        if let Some(key) = self.preserved.take() {
                            let _ = keystrokes.UnpreserveKey(&GUID_TOGGLE_KEY, &key);
                        }
                        let _ = keystrokes.UnadviseKeyEventSink(self.client_id.get());
                    }
                    if let Ok(source) = thread_mgr.cast::<ITfSource>() {
                        for cell in [&self.thread_sink_cookie, &self.profile_sink_cookie] {
                            let cookie = cell.replace(u32::MAX);
                            if cookie != u32::MAX {
                                let _ = source.UnadviseSink(cookie);
                            }
                        }
                    }
                }
            }
            crate::osd::close();
            self.reset_state();
            self.client_id.set(0);
            Ok(())
        })
    }
}

impl ITfTextInputProcessorEx_Impl for TextService_Impl {
    fn ActivateEx(&self, ptim: Ref<'_, ITfThreadMgr>, tid: u32, _flags: u32) -> Result<()> {
        ITfTextInputProcessor_Impl::Activate(self, ptim, tid)
    }
}

impl ITfKeyEventSink_Impl for TextService_Impl {
    fn OnSetFocus(&self, _foreground: BOOL) -> Result<()> {
        Ok(())
    }

    fn OnTestKeyDown(
        &self,
        _pic: Ref<'_, ITfContext>,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> Result<BOOL> {
        Ok(crate::guard(false, || self.decide(wparam, lparam) != Decision::Ignore).into())
    }

    fn OnTestKeyUp(
        &self,
        _pic: Ref<'_, ITfContext>,
        _wparam: WPARAM,
        _lparam: LPARAM,
    ) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnKeyDown(&self, pic: Ref<'_, ITfContext>, wparam: WPARAM, lparam: LPARAM) -> Result<BOOL> {
        crate::guard(Ok(false.into()), || {
            let Ok(context) = pic.ok() else {
                return Ok(false.into());
            };
            let decision = self.decide(wparam, lparam);
            let result = {
                let mut engine = self.engine.borrow_mut();
                match decision {
                    Decision::Ignore => return Ok(false.into()),
                    Decision::Type(c) => engine.key(c),
                    Decision::Backspace => engine.backspace(),
                    Decision::Escape => engine.escape(),
                    Decision::CommitWith(c) => {
                        let mut text = engine.commit();
                        text.push(c);
                        KeyResult::Commit(text)
                    }
                    Decision::CommitAndResend => KeyResult::Commit(engine.commit()),
                }
            };
            match result {
                KeyResult::Composing(text) => {
                    if self.show(context, text, false).is_err() {
                        self.reset_state();
                    }
                    Ok(true.into())
                }
                KeyResult::Commit(text) => {
                    // Luôn "ăn" phím rồi tự xử lý: Firefox, Excel, Zed bỏ mất phím nếu ta trả về
                    // FALSE ở đây sau khi OnTestKeyDown đã nhận phím (composition chưa kịp đóng).
                    let _ = self.show(context, text, true);
                    if decision == Decision::CommitAndResend {
                        resend_key(wparam, lparam);
                    }
                    Ok(true.into())
                }
                KeyResult::Pass => Ok(false.into()),
            }
        })
    }

    fn OnKeyUp(&self, _pic: Ref<'_, ITfContext>, _wparam: WPARAM, _lparam: LPARAM) -> Result<BOOL> {
        Ok(false.into())
    }

    fn OnPreservedKey(&self, _pic: Ref<'_, ITfContext>, rguid: *const GUID) -> Result<BOOL> {
        let eaten = crate::guard(false, || {
            if rguid.is_null() || unsafe { *rguid } != GUID_TOGGLE_KEY {
                return false;
            }
            self.toggle();
            true
        });
        Ok(eaten.into())
    }
}

impl ITfThreadMgrEventSink_Impl for TextService_Impl {
    fn OnInitDocumentMgr(&self, _pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnUninitDocumentMgr(&self, _pdim: Ref<'_, ITfDocumentMgr>) -> Result<()> {
        Ok(())
    }

    fn OnSetFocus(
        &self,
        _focus: Ref<'_, ITfDocumentMgr>,
        _prev: Ref<'_, ITfDocumentMgr>,
    ) -> Result<()> {
        crate::guard((), || {
            self.commit_pending();
            crate::appconfig::refresh();
            // Fallback in case an app did not deliver OnActivated for a profile switch.
            self.sync_profile();
        });
        Ok(())
    }

    fn OnPushContext(&self, _pic: Ref<'_, ITfContext>) -> Result<()> {
        Ok(())
    }

    fn OnPopContext(&self, _pic: Ref<'_, ITfContext>) -> Result<()> {
        Ok(())
    }
}

impl ITfActiveLanguageProfileNotifySink_Impl for TextService_Impl {
    fn OnActivated(&self, clsid: *const GUID, profile: *const GUID, activated: BOOL) -> Result<()> {
        crate::guard((), || {
            if clsid.is_null() || profile.is_null() || !activated.as_bool() {
                return;
            }
            let (clsid, profile) = unsafe { (*clsid, *profile) };
            if clsid == CLSID_TEXT_SERVICE {
                if let Some(method) = method_for_profile(&profile) {
                    self.set_method(method);
                }
            }
        });
        Ok(())
    }
}

impl ITfCompositionSink_Impl for TextService_Impl {
    fn OnCompositionTerminated(
        &self,
        _ec: u32,
        _composition: Ref<'_, ITfComposition>,
    ) -> Result<()> {
        crate::guard((), || self.reset_state());
        Ok(())
    }
}
