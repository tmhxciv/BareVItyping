# EV-typing: kế hoạch tổng

## Mục tiêu và phạm vi
- Bộ gõ tiếng Việt cho Windows, chỉ dùng cá nhân (Đại Ca). TSF text service, Rust.
- Ngoài phạm vi: macro/gõ tắt, ứng dụng Win32/IMM32 cũ (không làm hook dự phòng), bản x86.

## Kiến trúc (đã chốt 2026-12-11)
- Cargo workspace: `ev-engine` (thuần Rust, VNI/Telex, kiểm tra chính tả), `ev-config` (đọc/ghi config.toml),
  `ev-tsf` (DLL COM TSF, composition qua edit session), `ev-typetest` (gõ thử tự động trong app thật).
- Cấu hình: `C:\ProgramData\EVtyping\config.toml` (dùng chung cho app Store/sandbox).
- Cài đặt: `tools\install.ps1 -SkipBuild` (cần Administrator), gỡ: `tools\uninstall.ps1`.
- Tài liệu thiết kế: https://claude.ai/artifact/4PvQvZLjNQ8mLfDKzK51UY

## Công cụ và lệnh
- Rust stable (MSVC trên máy Đại Ca), edition theo workspace.
- Test: `cargo test` · Lint: `cargo clippy --workspace --all-targets -- -D warnings` · Format: `cargo fmt --all -- --check`
- Build DLL: `cargo build --release -p ev-tsf`
- Gõ thử: `cargo run -p ev-engine --example thu -- telex`; trong app thật: `cargo run -p ev-typetest -- --window "Notepad"`

## Quy ước
- Mọi thứ trong repo bằng tiếng Anh (tên, comment mới, commit). File trong `.plan/` bằng tiếng Việt.
  Comment tiếng Việt cũ giữ nguyên, không dịch.
- Nhánh: `task/<slug>`. Git chỉ ở máy Đại Ca (D:\codeproject\EVtyping), không có GitHub, không push.
- `.plan/` được commit vào git.

## Nhật ký quyết định
- 2026-12-11: Rust + TSF (tương thích app tốt hơn hook). VNI là kiểu gõ chính.
- 2026-12-11: Dấu kiểu mới (hoà, thuỷ) mặc định. Không gõ tắt.
- 2026-12-11: Bật/tắt theo từng app bằng Alt+Z, nhớ trong config.toml; app chưa có trong danh sách mặc định tiếng Anh.
- 2026-12-15: Thêm Telex dưới dạng bộ gõ thứ hai: "EV-typing VNI" và "EV-typing Telex" (hai TSF profile, một DLL); Đại Ca add bộ nào dùng bộ đó.

## Giai đoạn / task
- Giai đoạn 1: engine VNI + test (xong, 337a38c)
- Giai đoạn 2: DLL TSF (xong, fe3d41e)
- Giai đoạn 3: per-app Alt+Z, sửa Firefox/Excel/Zed, ev-typetest (xong, 3170f85)
- Task telex: thêm Telex và chọn VNI/Telex (xong, review PASS r1, Đại Ca gõ thử OK, merge vào main) → [task-telex.md](task-telex.md)
- Task installer: bộ cài Inno Setup + README chính thức (đang lập kế hoạch, chờ duyệt) → [task-installer.md](task-installer.md)

## Câu hỏi còn mở
- (không)
