# Review r1: installer   Verdict: PASS
Reviewed: ba9f479..26bfbf7 (task/installer)

Đã đọc: `installer/evtyping.iss`, `installer/keyboard.ps1`, `tools/build-installer.ps1`, `tools/verify-install.ps1`,
`tools/install.ps1`, `tools/uninstall.ps1`, `crates/ev-uninstall`, `crates/ev-tsf/src/register.rs`, README, Cargo.toml/lock.
Kiểm tra đã chạy trên máy Đại Ca (26bfbf7): fmt/clippy -D warnings/test qua; cài nâng cấp khi Notepad mở, gỡ bằng
`uninstall-BareVItyping.exe`, cài/gỡ bằng script dự phòng, cài lại: `verify-install.ps1` đều exit 0. Gõ: Đại Ca xác nhận.

| # | Severity | path:line | Problem | Expected fix | How to check | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | minor | installer/evtyping.iss (CurUninstallStepChanged) | `keyboard.ps1 -Remove` chạy bằng tài khoản đã nâng quyền; nếu Windows dùng một tài khoản admin khác để bấm UAC thì danh sách ngôn ngữ của người dùng thường không được dọn. | Chấp nhận: máy cá nhân, Đại Ca là admin. Bàn phím đã gỡ đăng ký không còn hoạt động. | — | Không sửa |
| 2 | minor | installer/evtyping.iss [Tasks] | Nâng cấp với ô VNI tick sẵn sẽ thêm lại VNI nếu Đại Ca đã bỏ nó (Inno nhớ lựa chọn lần trước trong giao diện, nhưng `/VERYSILENT` không có `/TASKS` thì dùng mặc định). | Chấp nhận; ghi chú. | — | Không sửa |
| 3 | minor | crates/ev-tsf (linker) | LNK4104: các hàm `Dll*` nên export PRIVATE. Có từ trước task này, không ảnh hưởng chạy. | Thêm file .def hoặc bỏ qua. | `cargo build --release -p ev-tsf` không còn cảnh báo | Để sau |
| 4 | minor | tools/install.ps1 | Script dự phòng chạy trên máy đã cài bằng setup sẽ xoá thư mục build của setup nhưng giữ mục trong Settings > Apps; gỡ từ Settings sau đó vẫn dọn sạch (đã đọc `VersionDirs`). | Chấp nhận, README đã ghi script không tạo mục Settings. | — | Không sửa |

Không có lỗi chặn. Done criteria của task đạt: bộ cài/bộ gỡ, nâng cấp không khởi động lại, README chính thức (tiếng Việt),
kiểm thử T1, T3–T6.

## Mô tả thay đổi (nháp)
Add Inno Setup installer (BareVItyping-Setup-<version>.exe) with versioned DLL folders, TSF registration, folder ACLs,
optional keyboard setup and an uninstall launcher (uninstall-BareVItyping.exe). Keep install.ps1/uninstall.ps1 as a
fallback, add build/verify scripts, remove the leftover CTF TIP key on unregister, bump to 1.0.0, rewrite the README.
