# EV-typing: kế hoạch tổng

## Mục tiêu và phạm vi
- Bộ gõ tiếng Việt cho Windows, chỉ dùng cá nhân (Đại Ca). TSF text service, Rust.
- Ngoài phạm vi: macro/gõ tắt, ứng dụng Win32/IMM32 cũ (không làm hook dự phòng), bản x86.

## Kiến trúc (đã chốt 2026-12-11)
- Cargo workspace: `ev-engine` (thuần Rust, VNI/Telex, kiểm tra chính tả), `ev-config` (đọc/ghi config.toml),
  `ev-tsf` (DLL COM TSF, composition qua edit session), `ev-typetest` (gõ thử tự động trong app thật).
- Cấu hình: `C:\ProgramData\EVtyping\config.toml` (dùng chung cho app Store/sandbox).
- Cài đặt: bộ cài Inno Setup 6.7+ (winget chỉ có 6.7.3) (`installer/evtyping.iss`) → `dist\BareVItyping-Setup-<ver>.exe` (+ `uninstall-BareVItyping.exe` gọi unins000.exe); DLL mỗi bản một thư mục
  `C:\Program Files\EVtyping\<ver>-<stamp>`; gỡ trong Settings > Apps. AppId `{6888E801-FC12-41E0-B50E-0EE5EA13FF25}`.
- Tài liệu thiết kế: https://claude.ai/artifact/4PvQvZLjNQ8mLfDKzK51UY

## Công cụ và lệnh
- Rust stable (MSVC trên máy Đại Ca), edition theo workspace.
- Test: `cargo test` · Lint: `cargo clippy --workspace --all-targets -- -D warnings` · Format: `cargo fmt --all -- --check`
- Build DLL: `cargo build --release -p ev-tsf`
- Bộ cài: `tools\build-installer.ps1`; kiểm tra bản đã cài: `tools\verify-install.ps1 [-ExpectRemoved]`.
- Gõ thử: `cargo run -p ev-engine --example thu -- telex`; trong app thật: `cargo run -p ev-typetest -- --window "Notepad"`

## Quy ước
- Mọi thứ trong repo bằng tiếng Anh (tên, comment mới, commit). File trong `.plan/` và `README.md` bằng tiếng Việt.
  Comment tiếng Việt cũ giữ nguyên, không dịch.
- Nhánh: `task/<slug>`. Git chỉ ở máy Đại Ca (D:\codeproject\EVtyping), không có GitHub, không push.
- `.plan/` được commit vào git.

## Nhật ký quyết định
- 2026-12-11: Rust + TSF (tương thích app tốt hơn hook). VNI là kiểu gõ chính.
- 2026-12-11: Dấu kiểu mới (hoà, thuỷ) mặc định. Không gõ tắt.
- 2026-12-11: Bật/tắt theo từng app bằng Alt+Z, nhớ trong config.toml; app chưa có trong danh sách mặc định tiếng Anh.
- 2026-12-15: Thêm Telex dưới dạng bộ gõ thứ hai: "EV-typing VNI" và "EV-typing Telex" (hai TSF profile, một DLL); Đại Ca add bộ nào dùng bộ đó.
- 2026-12-15: Bộ cài bằng Inno Setup (6.7.3 từ winget; đơn giản, nâng cấp không cần khởi động lại); giữ install.ps1/uninstall.ps1 làm cách cài dự phòng (Đại Ca yêu cầu). Version 1.0.0.
- 2026-12-15: Tên file: `BareVItyping-Setup-<ver>.exe` và `uninstall-BareVItyping.exe` (Đại Ca). Tên app vẫn là EV-typing.
- 2026-12-15: README viết như app phát hành, giữ tiếng Việt (Đại Ca yêu cầu).

## Giai đoạn / task
- Giai đoạn 1: engine VNI + test (xong, 337a38c)
- Giai đoạn 2: DLL TSF (xong, fe3d41e)
- Giai đoạn 3: per-app Alt+Z, sửa Firefox/Excel/Zed, ev-typetest (xong, 3170f85)
- Task telex: thêm Telex và chọn VNI/Telex (xong, review PASS r1, Đại Ca gõ thử OK, merge vào main) → [task-telex.md](task-telex.md)
- Task installer: bộ cài Inno Setup + README chính thức (đang làm: Đại Ca duyệt kế hoạch, làm luôn trong một thread) → [task-installer.md](task-installer.md)

## Câu hỏi còn mở
- (không)
