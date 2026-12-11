# EV-typing

Bộ gõ tiếng Việt cho Windows, viết bằng Rust, chạy dưới dạng TSF text service. Chỉ dùng cá nhân.

Tài liệu thiết kế: https://claude.ai/artifact/4PvQvZLjNQ8mLfDKzK51UY

## Cấu trúc

| Thư mục | Nội dung |
| --- | --- |
| `crates/ev-engine` | Engine VNI/Telex thuần Rust: đặt dấu, kiểm tra chính tả, khôi phục phím gốc. Không phụ thuộc Windows. |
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

Sau đó vào Settings > Time & language > Language & region > Tiếng Việt > Language options > Add a keyboard > EV-typing,
rồi đổi bàn phím bằng Win+Space. Gỡ: `tools\uninstall.ps1` (cũng cần quyền Administrator).
