# EV-typing

Bộ gõ tiếng Việt cho Windows 10/11, hỗ trợ hai kiểu gõ **VNI** và **Telex**. EV-typing chạy dưới dạng
bàn phím chuẩn của Windows (Text Services Framework), nên gõ được trong trình duyệt, Office, VS Code,
Notepad và các ứng dụng Store mà không cần chạy ngầm chương trình nào.

## Tính năng

- Hai bàn phím riêng: **EV-typing VNI** và **EV-typing Telex**, đổi bằng Win+Space như mọi bàn phím khác.
- Đặt dấu kiểu mới (hoà, thuỷ) và đặt dấu tự do: gõ dấu ở cuối từ vẫn đúng chỗ (`tieng61` → tiếng).
- Kiểm tra chính tả: từ không phải tiếng Việt được giữ nguyên như đã gõ (`windows`, `case`, `h264`).
- Bật/tắt tiếng Việt riêng cho từng ứng dụng bằng **Alt+Z**, nhớ cả sau khi khởi động lại máy.
- Không gạch chân chữ đang gõ; Backspace xoá đúng một ký tự; Esc trả từ đang gõ về phím gốc.

## Yêu cầu

- Windows 10 hoặc 11, bản 64-bit (x64).
- Quyền Administrator để cài đặt.

## Cài đặt

1. Chạy `BareVItyping-Setup-<phiên bản>.exe`. Nếu Windows SmartScreen hiện cảnh báo, bấm **More info** > **Run anyway**
   (bộ cài chưa được ký số).
2. Bấm **Yes** ở hộp thoại quyền Administrator.
3. Ở trang **Select Additional Tasks**, chọn bàn phím muốn thêm vào Windows (mặc định: EV-typing VNI).
   Nếu máy chưa có Tiếng Việt, bộ cài tự thêm ngôn ngữ này.
4. Bấm **Win+Space** và chọn **EV-typing VNI** hoặc **EV-typing Telex**.

Nếu không tick bàn phím nào lúc cài, thêm tay: **Settings > Time & language > Language & region > Tiếng Việt >
Language options > Add a keyboard**.

Nâng cấp: chạy bộ cài bản mới, không cần gỡ bản cũ và không cần khởi động lại máy. Ứng dụng đang mở
tiếp tục dùng bản cũ cho tới khi được mở lại.

## Cách gõ

### VNI

| Phím | Kết quả | Phím | Kết quả |
| --- | --- | --- | --- |
| `1` | sắc (á) | `6` | â ê ô |
| `2` | huyền (à) | `7` | ơ ư |
| `3` | hỏi (ả) | `8` | ă |
| `4` | ngã (ã) | `9` | đ |
| `5` | nặng (ạ) | `0` | xoá dấu |

Ví dụ: `Vie65t Nam` → Việt Nam, `ngu7o7i2` hoặc `nguoi72` → người, `d9i` → đi.

### Telex

| Phím | Kết quả | Phím | Kết quả |
| --- | --- | --- | --- |
| `s` `f` `r` `x` `j` | sắc, huyền, hỏi, ngã, nặng | `z` | xoá dấu |
| `aa` `ee` `oo` | â ê ô | `dd` | đ |
| `aw` `ow` `uw` | ă ơ ư | `w` (đứng riêng) | ư |
| `uow` / `uwow` | ươ | gõ lặp (`ss`, `ww`) | huỷ, ví dụ `ww` → w |

Ví dụ: `nguwowif` hoặc `nguwoif` → người, `muaw` → mưa, `thuowr` → thuở.

### Quy tắc chung

- Gõ lặp phím dấu để huỷ dấu và giữ lại phím đó: `a11` → a1 (VNI), `ass` → as (Telex).
- Phím xoá dấu (`0` hoặc `z`): bấm lần đầu xoá dấu thanh, lần nữa xoá dấu phụ.
- Dấu tự dời đúng chỗ khi gõ thêm chữ: `hoa2n` → hoàn.

## Bật/tắt tiếng Việt theo ứng dụng

Bấm **Alt+Z** trong ứng dụng đang dùng để chuyển giữa tiếng Việt và tiếng Anh; một ô thông báo nhỏ hiện
trạng thái mới và kiểu gõ. Lựa chọn được nhớ theo từng ứng dụng. Ứng dụng chưa từng bấm Alt+Z sẽ gõ
tiếng Anh.

Cài đặt nằm trong `C:\ProgramData\EVtyping\config.toml` và có thể sửa tay:

```toml
toggle_key = "Alt+Z"          # ví dụ đổi thành "Ctrl+Shift+F9"
default = "english"           # hoặc "vietnamese" cho ứng dụng chưa có trong danh sách
vietnamese_apps = ["firefox.exe", "winword.exe"]
english_apps = ["code.exe"]
```

Ứng dụng đang mở cần mở lại mới nhận phím tắt mới.

## Gỡ cài đặt

**Settings > Apps > Installed apps > EV-typing > Uninstall**, hoặc chạy
`C:\Program Files\EVtyping\uninstall-BareVItyping.exe`. Bộ gỡ xoá bàn phím khỏi danh sách ngôn ngữ và
hỏi có xoá cài đặt Alt+Z không (mặc định giữ lại). File còn bị ứng dụng đang mở giữ sẽ được xoá ở lần
khởi động lại tiếp theo.

## Cài dự phòng bằng script

Khi bộ cài không dùng được, có thể cài/gỡ trực tiếp từ mã nguồn bằng PowerShell **quyền Administrator**:

```powershell
powershell -ExecutionPolicy Bypass -File tools\install.ps1      # build rồi cài (thêm -SkipBuild nếu đã build)
powershell -ExecutionPolicy Bypass -File tools\uninstall.ps1    # gỡ
```

Cách này không tạo mục trong Settings > Apps và không tự thêm bàn phím: thêm tay trong Settings như ở mục Cài đặt.
Nếu máy đang có bản cài bằng bộ cài, `uninstall.ps1` sẽ gọi bộ gỡ của nó.

## Xử lý sự cố

- **Không thấy bàn phím EV-typing khi bấm Win+Space:** thêm tay như ở mục Cài đặt, hoặc đăng xuất rồi
  đăng nhập lại.
- **Một ứng dụng không gõ được tiếng Việt:** bấm Alt+Z trong ứng dụng đó, có thể nó đang ở chế độ tiếng Anh.
- **Sau khi nâng cấp vẫn thấy lỗi cũ:** đóng hẳn rồi mở lại ứng dụng đó.
- Một số ứng dụng Win32 rất cũ không hỗ trợ bàn phím TSF và không gõ được bằng EV-typing.

## Build từ mã nguồn

Cần Rust (toolchain MSVC) và Inno Setup 6.7 trở lên (`winget install --id JRSoftware.InnoSetup -e`).

```powershell
cargo test                                             # chạy toàn bộ test
cargo run -p ev-engine --example thu -- telex          # gõ thử engine trong terminal (bỏ "-- telex" để thử VNI)
powershell -ExecutionPolicy Bypass -File tools\build-installer.ps1   # ra dist\BareVItyping-Setup-<phiên bản>.exe
powershell -ExecutionPolicy Bypass -File tools\verify-install.ps1    # kiểm tra bản đã cài
```

| Thư mục | Nội dung |
| --- | --- |
| `crates/ev-engine` | Engine VNI/Telex thuần Rust: đặt dấu, kiểm tra chính tả. Ca kiểm thử trong `tests/data/*.txt`. |
| `crates/ev-config` | Đọc/ghi `config.toml`. |
| `crates/ev-tsf` | DLL bàn phím TSF. |
| `crates/ev-typetest` | Gõ thử tự động vào một cửa sổ đang mở. |
| `crates/ev-uninstall` | `uninstall-BareVItyping.exe`, gọi bộ gỡ của Inno Setup. |
| `installer` | Script bộ cài Inno Setup. |
| `tools` | Script build bộ cài, kiểm tra cài đặt, cài/gỡ dự phòng. |

## Giấy phép

MIT.
