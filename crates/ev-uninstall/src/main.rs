//! `uninstall-BareVItyping.exe`: starts the Inno Setup uninstaller (`unins000.exe`) that sits next
//! to it. Inno Setup cannot rename its uninstaller, so this gives it a readable name.
//! Arguments (such as `/VERYSILENT`) are passed through.
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    use windows::core::{w, HSTRING, PCWSTR};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, SW_SHOWNORMAL};

    let dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.to_path_buf()));
    let uninstaller = dir.and_then(|d| {
        (0..1000)
            .map(|i| d.join(format!("unins{i:03}.exe")))
            .find(|p| p.is_file())
    });
    let Some(path) = uninstaller else {
        unsafe {
            MessageBoxW(
                None,
                w!("The EV-typing uninstaller was not found next to this program."),
                w!("EV-typing"),
                MB_ICONERROR,
            );
        }
        std::process::exit(1);
    };
    let params = HSTRING::from(std::env::args().skip(1).collect::<Vec<_>>().join(" "));
    let file = HSTRING::from(path.as_os_str());
    // ShellExecute (not CreateProcess) so the uninstaller can ask for elevation.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &file,
            &params,
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    if result.0 as isize <= 32 {
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {}
