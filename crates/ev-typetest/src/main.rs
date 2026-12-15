//! Gõ thử EV-typing trong ứng dụng thật.
//!
//! Gửi phím ảo (giống bàn phím thật, đi qua TSF) vào cửa sổ có tiêu đề chứa chuỗi cho trước,
//! rồi Ctrl+A, Ctrl+C và đọc lại clipboard để so với kết quả mong đợi.
//!
//! ev-typetest --window "Notepad" [--file cases.txt] [--delay 20] [--no-clear] [--excel] [--telex]
//!
//! --telex: test the "EV-typing Telex" keyboard (probe "as", Telex default cases) instead of VNI.
//! --excel: gõ vào ô đang chọn, Enter, quay lên ô đó rồi Ctrl+C (Excel không có Ctrl+A trong ô).
//!
//! File ca thử cùng định dạng với crates/ev-engine/tests/data/*.txt (phím<TAB>kết quả,
//! "<" là Backspace, "~" là Esc). Mặc định dùng một bộ ca ngắn có sẵn.
//! Trước khi chạy, bộ gõ kiểm tra EV-typing đang bật trong cửa sổ (gõ "a1", hoặc "as" với --telex, phải ra "á");
//! nếu chưa, nó bấm Win+Space tối đa 4 lần để chuyển.

#[cfg(not(windows))]
fn main() {
    eprintln!("ev-typetest chỉ chạy trên Windows.");
}

#[cfg(windows)]
fn main() {
    win::main();
}

#[cfg(windows)]
mod win {
    use std::{thread::sleep, time::Duration};
    use windows::core::BOOL;
    use windows::Win32::Foundation::{HANDLE, HGLOBAL, HWND, LPARAM};
    use windows::Win32::System::DataExchange::{
        CloseClipboard, EmptyClipboard, GetClipboardData, OpenClipboard,
    };
    use windows::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows::Win32::System::Ole::CF_UNICODETEXT;
    use windows::Win32::UI::Input::KeyboardAndMouse::{
        MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS,
        KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_BACK, VK_CONTROL, VK_DELETE, VK_ESCAPE,
        VK_LWIN, VK_MENU, VK_OEM_COMMA, VK_OEM_PERIOD, VK_RETURN, VK_SHIFT, VK_SPACE, VK_UP,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextW, IsWindowVisible, SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    const DEFAULT_CASES: &str = "tie6ng1\ttiếng\nVie65t Nam\tViệt Nam\nhoa2\thoà\nthuy3\tthuỷ\nngu7o7i2\tngười\nnguoi72\tngười\nd9a6u2\tđầu\nmo65t hai ba\tmột hai ba\nh264 v2\th264 v2\na11\ta1\ntoa1n<\ttoá\nWindows\tWindows\nxin chao2 ca1c ba5n.\txin chào các bạn.\n";

    const DEFAULT_TELEX_CASES: &str = "tieengs\ttiếng\nVieejt Nam\tViệt Nam\nhoaf\thoà\nthuyr\tthuỷ\nnguwowif\tngười\nnguwoif\tngười\nddaauf\tđầu\nmootj hai ba\tmột hai ba\nmuaw\tmưa\nthuowr\tthuở\nww\tw\nclass\tclass\ntoasn<\ttoá\nWindows\tWindows\nxin chaof casc banj.\txin chào các bạn.\n";

    struct Opts {
        window: String,
        file: Option<String>,
        delay: u64,
        clear: bool,
        excel: bool,
        telex: bool,
    }

    fn parse_args() -> Opts {
        let mut o = Opts {
            window: String::new(),
            file: None,
            delay: 20,
            clear: true,
            excel: false,
            telex: false,
        };
        let mut args = std::env::args().skip(1);
        while let Some(a) = args.next() {
            match a.as_str() {
                "--window" => o.window = args.next().unwrap_or_default(),
                "--file" => o.file = args.next(),
                "--delay" => o.delay = args.next().and_then(|d| d.parse().ok()).unwrap_or(20),
                "--no-clear" => o.clear = false,
                "--excel" => o.excel = true,
                "--telex" => o.telex = true,
                _ => {
                    eprintln!("Tham số lạ: {a}");
                    std::process::exit(2);
                }
            }
        }
        if o.window.is_empty() {
            eprintln!("Cần --window \"<một phần tiêu đề cửa sổ>\"");
            std::process::exit(2);
        }
        o
    }

    fn find_window(needle: &str) -> Option<HWND> {
        struct Search {
            needle: String,
            found: Option<HWND>,
        }
        unsafe extern "system" fn cb(hwnd: HWND, lp: LPARAM) -> BOOL {
            let s = &mut *(lp.0 as *mut Search);
            if !IsWindowVisible(hwnd).as_bool() {
                return true.into();
            }
            let mut buf = [0u16; 512];
            let n = GetWindowTextW(hwnd, &mut buf) as usize;
            let title = String::from_utf16_lossy(&buf[..n]).to_lowercase();
            if title.contains(&s.needle) {
                s.found = Some(hwnd);
                return false.into();
            }
            true.into()
        }
        let mut s = Search {
            needle: needle.to_lowercase(),
            found: None,
        };
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut s as *mut Search as isize));
        }
        s.found
    }

    fn key_input(vk: VIRTUAL_KEY, up: bool) -> INPUT {
        let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) } as u16;
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: scan,
                    dwFlags: if up {
                        KEYEVENTF_KEYUP
                    } else {
                        KEYBD_EVENT_FLAGS(0)
                    },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    fn send(inputs: &[INPUT]) {
        unsafe {
            SendInput(inputs, std::mem::size_of::<INPUT>() as i32);
        }
    }

    fn tap(vk: VIRTUAL_KEY) {
        send(&[key_input(vk, false), key_input(vk, true)]);
    }

    fn chord(modifier: VIRTUAL_KEY, vk: VIRTUAL_KEY) {
        send(&[
            key_input(modifier, false),
            key_input(vk, false),
            key_input(vk, true),
            key_input(modifier, true),
        ]);
    }

    fn vk_for(c: char) -> Option<(VIRTUAL_KEY, bool)> {
        match c {
            'a'..='z' => Some((VIRTUAL_KEY(c.to_ascii_uppercase() as u16), false)),
            'A'..='Z' => Some((VIRTUAL_KEY(c as u16), true)),
            '0'..='9' => Some((VIRTUAL_KEY(c as u16), false)),
            ' ' => Some((VK_SPACE, false)),
            '.' => Some((VK_OEM_PERIOD, false)),
            ',' => Some((VK_OEM_COMMA, false)),
            '<' => Some((VK_BACK, false)),
            '~' => Some((VK_ESCAPE, false)),
            _ => None,
        }
    }

    fn type_keys(keys: &str, delay: u64) {
        for c in keys.chars() {
            match vk_for(c) {
                Some((vk, true)) => chord(VK_SHIFT, vk),
                Some((vk, false)) => tap(vk),
                None => eprintln!("  (bỏ qua ký tự không gõ được: {c:?})"),
            }
            sleep(Duration::from_millis(delay));
        }
    }

    fn read_clipboard() -> Option<String> {
        unsafe {
            OpenClipboard(None).ok()?;
            let result = (|| {
                let h: HANDLE = GetClipboardData(CF_UNICODETEXT.0 as u32).ok()?;
                let g = HGLOBAL(h.0);
                let p = GlobalLock(g) as *const u16;
                if p.is_null() {
                    return None;
                }
                let mut len = 0;
                while *p.add(len) != 0 {
                    len += 1;
                }
                let s = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
                let _ = GlobalUnlock(g);
                Some(s)
            })();
            let _ = CloseClipboard();
            result
        }
    }

    fn clear_clipboard() {
        unsafe {
            if OpenClipboard(None).is_ok() {
                let _ = EmptyClipboard();
                let _ = CloseClipboard();
            }
        }
    }

    /// Gõ `keys` vào ô đang focus và đọc lại toàn bộ nội dung.
    fn run_case(keys: &str, o: &Opts) -> Option<String> {
        if o.excel {
            tap(VK_DELETE);
            sleep(Duration::from_millis(80));
            type_keys(keys, o.delay);
            tap(VK_RETURN);
            sleep(Duration::from_millis(150));
            tap(VK_UP);
            sleep(Duration::from_millis(100));
            clear_clipboard();
            chord(VK_CONTROL, VIRTUAL_KEY(b'C' as u16));
            sleep(Duration::from_millis(250));
            let text = read_clipboard()?;
            tap(VK_ESCAPE);
            return Some(text.trim_end_matches(['\r', '\n']).to_string());
        }
        if o.clear {
            chord(VK_CONTROL, VIRTUAL_KEY(b'A' as u16));
            sleep(Duration::from_millis(60));
            tap(VK_DELETE);
            sleep(Duration::from_millis(60));
        }
        type_keys(keys, o.delay);
        sleep(Duration::from_millis(150));
        clear_clipboard();
        chord(VK_CONTROL, VIRTUAL_KEY(b'A' as u16));
        sleep(Duration::from_millis(80));
        chord(VK_CONTROL, VIRTUAL_KEY(b'C' as u16));
        sleep(Duration::from_millis(250));
        let text = read_clipboard()?;
        Some(text.trim_end_matches(['\r', '\n']).to_string())
    }

    fn focus(hwnd: HWND) {
        unsafe {
            // Bấm nhả Alt để Windows cho phép đổi cửa sổ foreground.
            tap(VK_MENU);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = SetForegroundWindow(hwnd);
        }
        sleep(Duration::from_millis(400));
    }

    /// Keys that give "á" only with the keyboard under test ("a1" in VNI, "as" in Telex).
    fn probe(o: &Opts) -> &'static str {
        if o.telex {
            "as"
        } else {
            "a1"
        }
    }

    fn ensure_ev_typing(o: &Opts) -> bool {
        for attempt in 0..5 {
            if run_case(probe(o), o).as_deref() == Some("á") {
                if o.clear {
                    run_case("", o);
                }
                return true;
            }
            if attempt < 4 {
                chord(VK_LWIN, VK_SPACE);
                sleep(Duration::from_millis(700));
                tap(VK_ESCAPE); // đóng bảng chọn bộ gõ nếu còn mở
                sleep(Duration::from_millis(300));
            }
        }
        false
    }

    pub fn main() {
        let o = parse_args();
        let Some(hwnd) = find_window(&o.window) else {
            eprintln!("Không tìm thấy cửa sổ có tiêu đề chứa {:?}", o.window);
            std::process::exit(2);
        };
        focus(hwnd);
        if !ensure_ev_typing(&o) {
            let name = if o.telex {
                "EV-typing Telex"
            } else {
                "EV-typing VNI"
            };
            eprintln!(
                "Could not switch this window to {name} (typing {:?} did not give \"á\").",
                probe(&o)
            );
            std::process::exit(3);
        }
        let data = match &o.file {
            Some(f) => std::fs::read_to_string(f).expect("không đọc được file ca thử"),
            None if o.telex => DEFAULT_TELEX_CASES.to_string(),
            None => DEFAULT_CASES.to_string(),
        };
        let (mut pass, mut fail) = (0, 0);
        for line in data
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        {
            let (keys, expected) = line.split_once('\t').unwrap_or((line, ""));
            let got = run_case(keys, &o);
            if got.as_deref() == Some(expected) {
                pass += 1;
                println!("ĐÚNG  {keys:?} -> {expected:?}");
            } else {
                fail += 1;
                println!("SAI   {keys:?}: mong đợi {expected:?}, nhận {got:?}");
            }
        }
        println!("Kết quả: {pass} đúng, {fail} sai");
        std::process::exit(if fail == 0 { 0 } else { 1 });
    }
}
