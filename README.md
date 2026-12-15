# EV-typing

Bộ gõ tiếng Việt cho Windows, viết bằng Rust, chạy dưới dạng TSF text service. Chỉ dùng cá nhân.

Tài liệu thiết kế: https://claude.ai/artifact/4PvQvZLjNQ8mLfDKzK51UY

## Cấu trúc

| Thư mục | Nội dung |
| --- | --- |
| `crates/ev-engine` | Engine VNI/Telex thuần Rust: đặt dấu, kiểm tra chính tả, khôi phục phím gốc. Không phụ thuộc Windows. |
| `crates/ev-config` | Đọc/ghi file cấu hình (phím bật/tắt, danh sách ứng dụng gõ tiếng Việt/Anh). |
| `crates/ev-typetest` | Công cụ gõ thử tự động vào một cửa sổ đang mở. |
| `crates/ev-tsf` | DLL TSF: nhận phím, gọi `ev-engine`, ghi chữ bằng composition. |
| `tools` | Script cài/gỡ bộ gõ. |

## Lệnh hay dùng

```powershell
cargo test                                   # chạy toàn bộ test
cargo run -p ev-engine --example thu         # gõ thử VNI trong terminal
cargo run -p ev-engine --example thu -- telex
```

Ca kiểm thử nằm trong `crates/ev-engine/tests/data/*.txt`, mỗi dòng: `phím gõ<TAB>kết quả`.
Trong đó `<` là Backspace, `~` là Esc. Thêm ca mới chỉ cần thêm dòng.

## Quy tắc đã cài (giai đoạn 1)

- VNI (mặc định) và Telex; dấu kiểu mới (hoà, thuỷ), có tùy chọn kiểu cũ.
- Đặt dấu tự do: gõ dấu ở cuối từ vẫn đúng (`tieng61` ra tiếng), dấu tự dời khi gõ thêm chữ.
- Gõ lặp để hủy: `a11` ra `a1`, `a66` ra `a6`; phần còn lại của từ gõ nguyên văn.
- `0` (VNI) / `z` (Telex): xóa dấu thanh, bấm lần nữa xóa dấu phụ.
- Kiểm tra chính tả: từ không phải tiếng Việt trả về đúng phím đã gõ (`h264`, `v2`, `case`, `windows`).
- Backspace xóa đúng một ký tự hiển thị, dấu thanh không nhảy chỗ. Esc trả từ đang gõ về phím gốc.

## Cài bộ gõ (giai đoạn 2 trở đi)

```powershell
cargo build --release -p ev-tsf
# PowerShell quyền Administrator:
powershell -ExecutionPolicy Bypass -File tools\install.ps1 -SkipBuild
```

Sau đó vào Settings > Time & language > Language & region > Tiếng Việt > Language options > Add a keyboard > EV-typing VNI hoặc EV-typing Telex,
rồi đổi bàn phím bằng Win+Space. Gỡ: `tools\uninstall.ps1` (cũng cần quyền Administrator).

## Input methods: VNI and Telex

The DLL registers two keyboards under Vietnamese: **EV-typing VNI** and **EV-typing Telex**.
Add the one you use (or both) in Settings and switch with Win+Space; a half-typed word is committed
when you switch. Alt+Z and the per-app list are shared by both, and the Alt+Z notice shows the method.

| Telex | Result | Telex | Result |
| --- | --- | --- | --- |
| `s` `f` `r` `x` `j` | sắc, huyền, hỏi, ngã, nặng | `z` | remove tone |
| `aa` `ee` `oo` | â ê ô | `dd` | đ |
| `aw` `ow` `uw` | ă ơ ư | `w` (alone) | ư |
| `uow` / `uwow` | ươ | typed twice (`ss`, `ww`) | undo, e.g. `ww` → w |

Example: `nguwowif` or `nguwoif` → người, `muaw` → mưa, `thuowr` → thuở.

## Bật/tắt tiếng Việt theo từng ứng dụng

Bấm **Alt+Z** trong ứng dụng đang dùng để chuyển tiếng Việt / tiếng Anh; một ô chữ nhỏ báo trạng thái mới.
Lựa chọn được nhớ theo tên file exe trong `C:\ProgramData\EVtyping\config.toml`, kể cả sau khi khởi động lại.
Ứng dụng chưa từng bấm Alt+Z thì theo `default` (mặc định `"english"`). Sửa tay file được, ví dụ đổi phím:
`toggle_key = "Ctrl+Shift+F9"` (ứng dụng đang mở cần mở lại mới nhận phím mới).
