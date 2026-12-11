//! Bật/tắt tiếng Việt theo từng ứng dụng, nhớ trong file cấu hình dùng chung
//! `C:\ProgramData\EVtyping\config.toml` (ứng dụng Store/sandbox cũng đọc ghi được, khác với %APPDATA%).

use ev_config::{Hotkey, Settings};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::SystemTime;

/// Tiếng Việt đang bật cho ứng dụng này (cả tiến trình, mọi luồng).
static ENABLED: AtomicBool = AtomicBool::new(false);

struct State {
    modified: Option<SystemTime>,
    settings: Settings,
}

static STATE: Mutex<Option<State>> = Mutex::new(None);

fn path() -> PathBuf {
    let base = std::env::var_os("ProgramData").unwrap_or_else(|| "C:\\ProgramData".into());
    PathBuf::from(base).join("EVtyping").join("config.toml")
}

fn exe_name() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()))
        .unwrap_or_default()
}

fn modified() -> Option<SystemTime> {
    std::fs::metadata(path()).and_then(|m| m.modified()).ok()
}

fn read() -> Settings {
    std::fs::read_to_string(path())
        .map(|t| Settings::parse(&t))
        .unwrap_or_default()
}

pub fn enabled() -> bool {
    ENABLED.load(Ordering::Relaxed)
}

/// Đọc lại file nếu đã đổi (do tiến trình khác hoặc sửa tay). Gọi khi kích hoạt và khi đổi ô nhập liệu.
pub fn refresh() {
    let Ok(mut state) = STATE.lock() else { return };
    let stamp = modified();
    if let Some(s) = state.as_ref() {
        if s.modified == stamp {
            return;
        }
    }
    let settings = read();
    ENABLED.store(settings.is_vietnamese(&exe_name()), Ordering::Relaxed);
    *state = Some(State {
        modified: stamp,
        settings,
    });
}

pub fn toggle_key() -> Hotkey {
    refresh();
    STATE
        .lock()
        .ok()
        .and_then(|s| s.as_ref().map(|s| s.settings.toggle_key))
        .unwrap_or(Hotkey::DEFAULT)
}

/// Đảo trạng thái cho ứng dụng này và ghi vào file. Trả về trạng thái mới (true = tiếng Việt).
pub fn toggle() -> bool {
    let on = !enabled();
    ENABLED.store(on, Ordering::Relaxed);
    if let Ok(mut state) = STATE.lock() {
        // Đọc lại ngay trước khi ghi để không đè thay đổi của ứng dụng khác.
        let mut settings = read();
        settings.set_vietnamese(&exe_name(), on);
        let _ = write(&settings);
        *state = Some(State {
            modified: modified(),
            settings,
        });
    }
    on
}

fn write(settings: &Settings) -> std::io::Result<()> {
    let path = path();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    // Ghi file tạm rồi đổi tên, để tiến trình khác không bao giờ đọc phải file ghi dở.
    let tmp = path.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, settings.to_text())?;
    std::fs::rename(&tmp, &path).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
