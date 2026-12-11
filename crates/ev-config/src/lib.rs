//! Cấu hình EV-typing: phím bật/tắt và danh sách ứng dụng gõ tiếng Anh.
//!
//! File là một tập con nhỏ của TOML, để người dùng sửa tay được:
//!
//! ```toml
//! toggle_key = "Alt+Z"
//! default = "english"
//! vietnamese_apps = ["firefox.exe", "winword.exe"]
//! english_apps = ["code.exe"]
//! ```
//!
//! Ứng dụng không có trong danh sách nào thì theo `default`.

/// Phím tắt: tổ hợp Ctrl/Alt/Shift với một phím ảo (VK) của Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub vk: u16,
}

impl Hotkey {
    pub const DEFAULT: Hotkey = Hotkey {
        ctrl: false,
        alt: true,
        shift: false,
        vk: b'Z' as u16,
    };

    /// Đọc dạng "Alt+Z", "Ctrl+Shift+F9", "Ctrl+`". Cần ít nhất một phím Ctrl hoặc Alt.
    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut key = Hotkey {
            ctrl: false,
            alt: false,
            shift: false,
            vk: 0,
        };
        let parts: Vec<&str> = s.split('+').map(str::trim).collect();
        let (last, mods) = parts.split_last()?;
        for m in mods {
            match m.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => key.ctrl = true,
                "alt" => key.alt = true,
                "shift" => key.shift = true,
                _ => return None,
            }
        }
        key.vk = vk_from_name(last)?;
        (key.ctrl || key.alt).then_some(key)
    }

    pub fn name(&self) -> String {
        let mut s = String::new();
        for (on, n) in [
            (self.ctrl, "Ctrl+"),
            (self.alt, "Alt+"),
            (self.shift, "Shift+"),
        ] {
            if on {
                s.push_str(n);
            }
        }
        s.push_str(&vk_name(self.vk));
        s
    }
}

fn vk_from_name(name: &str) -> Option<u16> {
    let upper = name.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    match bytes {
        [c] if c.is_ascii_alphanumeric() => Some(*c as u16),
        b"`" => Some(0xC0),
        _ => {
            let n: u16 = upper.strip_prefix('F')?.parse().ok()?;
            (1..=12).contains(&n).then_some(0x70 + n - 1)
        }
    }
}

fn vk_name(vk: u16) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => (vk as u8 as char).to_string(),
        0xC0 => "`".into(),
        0x70..=0x7B => format!("F{}", vk - 0x70 + 1),
        _ => format!("VK{vk:#04X}"),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Settings {
    pub toggle_key: Hotkey,
    /// Ứng dụng chưa có trong danh sách nào thì gõ tiếng Việt hay không.
    pub default_vietnamese: bool,
    /// Tên file exe (chữ thường) của các ứng dụng gõ tiếng Việt / tiếng Anh.
    pub vietnamese_apps: Vec<String>,
    pub english_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            toggle_key: Hotkey::DEFAULT,
            default_vietnamese: false,
            vietnamese_apps: Vec::new(),
            english_apps: Vec::new(),
        }
    }
}

impl Settings {
    /// Đọc file cấu hình; dòng nào sai thì bỏ qua, dùng giá trị mặc định.
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings::default();
        for line in text.lines() {
            let line = strip_comment(line).trim();
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            match key.trim() {
                "toggle_key" => {
                    if let Some(k) = quoted(value)
                        .into_iter()
                        .next()
                        .and_then(|v| Hotkey::parse(&v))
                    {
                        s.toggle_key = k;
                    }
                }
                "default" => match quoted(value).first().map(|v| v.to_lowercase()).as_deref() {
                    Some("vietnamese") => s.default_vietnamese = true,
                    Some("english") => s.default_vietnamese = false,
                    _ => {}
                },
                "vietnamese_apps" | "english_apps" => {
                    let vietnamese = key.trim() == "vietnamese_apps";
                    for app in quoted(value) {
                        s.set_vietnamese(&app, vietnamese);
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn to_text(&self) -> String {
        let list = |apps: &[String]| {
            apps.iter()
                .map(|a| format!("\"{a}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        format!(
            "# Cau hinh EV-typing. Sua tay duoc; ung dung dang mo can mo lai de nhan phim tat moi.\n\
             # Phim bat/tat tieng Viet cho ung dung dang dung, vi du \"Alt+Z\", \"Ctrl+Shift+F9\", \"Ctrl+`\".\n\
             toggle_key = \"{}\"\n\
             # Ung dung chua co trong danh sach nao: \"english\" hoac \"vietnamese\".\n\
             default = \"{}\"\n\
             # Danh sach ung dung (ten file exe). Bam phim tat trong ung dung de chuyen qua lai.\n\
             vietnamese_apps = [{}]\n\
             english_apps = [{}]\n",
            self.toggle_key.name(),
            if self.default_vietnamese { "vietnamese" } else { "english" },
            list(&self.vietnamese_apps),
            list(&self.english_apps),
        )
    }

    pub fn is_vietnamese(&self, exe: &str) -> bool {
        let exe = exe.to_lowercase();
        if self.vietnamese_apps.contains(&exe) {
            true
        } else if self.english_apps.contains(&exe) {
            false
        } else {
            self.default_vietnamese
        }
    }

    /// Ghi nhớ ứng dụng `exe` gõ tiếng Việt (true) hay tiếng Anh (false).
    pub fn set_vietnamese(&mut self, exe: &str, vietnamese: bool) {
        let exe = exe.trim().to_lowercase();
        if exe.is_empty() || exe.contains('"') {
            return;
        }
        self.vietnamese_apps.retain(|a| *a != exe);
        self.english_apps.retain(|a| *a != exe);
        let list = if vietnamese {
            &mut self.vietnamese_apps
        } else {
            &mut self.english_apps
        };
        list.push(exe);
        list.sort();
    }
}

/// Bỏ phần chú thích `#` nằm ngoài dấu nháy.
fn strip_comment(line: &str) -> &str {
    let mut in_quote = false;
    for (i, c) in line.char_indices() {
        match c {
            '"' => in_quote = !in_quote,
            '#' if !in_quote => return &line[..i],
            _ => {}
        }
    }
    line
}

/// Các chuỗi trong dấu nháy kép của một giá trị.
fn quoted(value: &str) -> Vec<String> {
    value
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys() {
        assert_eq!(Hotkey::parse("Alt+Z"), Some(Hotkey::DEFAULT));
        assert_eq!(Hotkey::parse("ctrl + `").unwrap().vk, 0xC0);
        let f9 = Hotkey::parse("Ctrl+Shift+F9").unwrap();
        assert_eq!((f9.ctrl, f9.shift, f9.vk), (true, true, 0x78));
        assert_eq!(f9.name(), "Ctrl+Shift+F9");
        assert_eq!(Hotkey::parse("Z"), None);
        assert_eq!(Hotkey::parse("Shift+Z"), None);
        assert_eq!(Hotkey::parse("Alt+Foo"), None);
    }

    #[test]
    fn round_trip() {
        let mut s = Settings::default();
        assert!(!s.is_vietnamese("firefox.exe"));
        s.set_vietnamese("Firefox.exe", true);
        s.set_vietnamese("code.exe", false);
        s.set_vietnamese("excel.exe", true);
        assert_eq!(s.vietnamese_apps, ["excel.exe", "firefox.exe"]);
        assert!(s.is_vietnamese("FIREFOX.EXE"));
        assert!(!s.is_vietnamese("code.exe"));
        assert_eq!(Settings::parse(&s.to_text()), s);
        s.set_vietnamese("firefox.exe", false);
        assert_eq!(s.vietnamese_apps, ["excel.exe"]);
        assert_eq!(s.english_apps, ["code.exe", "firefox.exe"]);
        s.default_vietnamese = true;
        assert!(s.is_vietnamese("zed.exe"));
        assert_eq!(Settings::parse(&s.to_text()), s);
    }

    #[test]
    fn lenient() {
        let s = Settings::parse(
            "# x\ntoggle_key = \"bad\"\nvietnamese_apps = [\"a.exe\", \"b#.exe\"] # note\ndefault = \"???\"\nfoo = 1",
        );
        assert_eq!(s.toggle_key, Hotkey::DEFAULT);
        assert!(!s.default_vietnamese);
        assert_eq!(s.vietnamese_apps, ["a.exe", "b#.exe"]);
        assert_eq!(Settings::parse(""), Settings::default());
    }
}
