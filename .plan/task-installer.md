# Task installer: đóng gói EV-typing thành bộ cài hoàn chỉnh

## Mục tiêu
- Một file `EVtyping-Setup-<version>.exe` cài/gỡ như ứng dụng thật: có trong Settings > Apps (Add/Remove
  Programs), gỡ được từ đó, nâng cấp đè bản cũ không cần khởi động lại máy.
- Viết lại `README.md` như README của một ứng dụng phát hành (tiếng Việt, theo yêu cầu Đại Ca), bỏ thông tin
  phát triển cũ (giai đoạn, link tài liệu thiết kế, lệnh dev rải rác).
- Kiểm thử bộ cài trên máy Đại Ca: cài mới, gõ, nâng cấp khi DLL đang bị app giữ, gỡ, cài lại.

Ngoài phạm vi: ký số (code signing; bộ cài chưa ký nên SmartScreen sẽ hỏi "Run anyway"), tự cập nhật,
bản x86/ARM64, giao diện cài đặt (settings app), icon riêng cho bàn phím, bộ cài tiếng Việt.

## Base
- Nhánh `task/installer` tạo từ `main` ba9f479 (Telex đã merge). Không có thay đổi chưa commit lúc lập kế hoạch.
- Git chỉ ở máy Đại Ca, không push, không PR.

## Hiện trạng (đã đọc)
- `tools/install.ps1`: cần Administrator; copy `target\release\ev_tsf.dll` vào
  `C:\Program Files\EVtyping\<yyyyMMdd-HHmmss>\`; icacls cho ALL APPLICATION PACKAGES (`*S-1-15-2-1`) RX;
  tạo `C:\ProgramData\EVtyping` (Users + ALL APP PACKAGES Modify, integrity low); `regsvr32 /u` các bản cũ,
  `regsvr32` bản mới; xoá thư mục cũ (thư mục bị app giữ thì để lần sau).
- `tools/uninstall.ps1`: `regsvr32 /u` mọi bản, xoá `C:\Program Files\EVtyping`.
- `crates/ev-tsf/src/register.rs`: `DllRegisterServer` ghi HKLM CLSID `{6887DDFF-07C1-444C-BDD2-9B0C95ADF68D}`,
  2 profile dưới LANGID 0x042A (VNI `{D27EBF84-4B50-49C1-8F7D-704480E76BDA}`,
  Telex `{417737CC-0643-421C-9544-1EEA55A067E6}`), 4 category. Icon = chính DLL (DLL chưa có icon).
- `Cargo.toml` workspace version `0.1.0`, license MIT; `.gitignore`: `/target`, `*.pdb`.
- README hiện trộn tiếng Việt/Anh, có mục "giai đoạn 1/2", link tài liệu thiết kế, lệnh dev.

## Chọn công nghệ bộ cài

| Lựa chọn | Ưu | Nhược |
| --- | --- | --- |
| **Inno Setup 7.x** (khuyên dùng; bản hiện tại 7.1.0) | Miễn phí, một file `.iss`, ra một `.exe`; có sẵn Add/Remove Programs, uninstaller, `[Code]` Pascal để gọi regsvr32/icacls, `runasoriginaluser` để thêm bàn phím vào đúng tài khoản người dùng; cài bằng winget | Không phải MSI (không cần với máy cá nhân) |
| WiX v6/v7 (MSI) | Chuẩn doanh nghiệp, GPO | XML dài, DLL đang bị giữ phải khởi động lại, custom action phức tạp; WiX từ v6 có phí "Open Source Maintenance Fee" cho người dùng có doanh thu |
| NSIS | Nhỏ gọn | Ngôn ngữ script khó đọc, tự viết uninstaller/registry ARP |

**Quyết định đề xuất: Inno Setup 7.x.** Lý do: ít code nhất cho đúng các việc cần làm (giữ cách cài theo thư mục
phiên bản để không phải khởi động lại, ACL, thêm bàn phím), dễ bảo trì một mình.

## Quyết định thiết kế (đề xuất, chờ Đại Ca duyệt)
1. Version ứng dụng `1.0.0` (bump `[workspace.package] version`). Bộ cài đọc version từ `Cargo.toml`.
2. Giữ cách cài theo thư mục phiên bản: DLL vào `C:\Program Files\EVtyping\<version>-<yyyyMMddHHmmss>\ev_tsf.dll`
   (stamp lúc build), vì DLL cũ đang bị mọi app giữ → không ghi đè được. Thư mục cũ: `regsvr32 /u` rồi xoá;
   không xoá được thì đánh dấu xoá khi khởi động lại (không bắt khởi động lại).
3. `AppId` cố định (GUID mới) → cài bản mới thay mục cũ trong Settings > Apps. `PrivilegesRequired=admin`,
   chỉ x64 (`ArchitecturesAllowed=x64compatible`, `ArchitecturesInstallIn64BitMode=x64compatible`),
   `MinVersion=10.0`, `CloseApplications=no` (không đóng app đang giữ DLL), `DisableProgramGroupPage=yes`
   (không tạo Start menu, IME không có exe).
4. Bộ cài tự thêm bàn phím vào danh sách ngôn ngữ của người dùng (task có ô tick, mặc định: VNI có tick,
   Telex không tick). Thêm Tiếng Việt nếu chưa có; khi tự thêm ngôn ngữ thì chỉ để bàn phím EV-typing
   (không thêm bàn phím Vietnamese của Microsoft, giống lựa chọn trước đây của Đại Ca). Chạy bằng
   `runasoriginaluser` để vào đúng tài khoản. Không bắt buộc: bỏ tick thì tự add trong Settings như cũ.
5. Gỡ cài đặt: `regsvr32 /u` mọi bản, bỏ các bàn phím EV-typing khỏi danh sách ngôn ngữ (best-effort),
   xoá `C:\Program Files\EVtyping` (file bị giữ → xoá khi khởi động lại). Hỏi "Delete your EV-typing settings?"
   (mặc định No) để xoá `C:\ProgramData\EVtyping`; gỡ im lặng (`/VERYSILENT`) thì giữ cấu hình.
6. Giao diện bộ cài tiếng Anh (Inno có sẵn); chuỗi hiển thị cho người dùng cũng tiếng Anh.
7. Bỏ `tools/install.ps1` và `tools/uninstall.ps1`; thay bằng `tools/build-installer.ps1` (build + đóng gói)
   và `tools/verify-install.ps1` (kiểm tra cài đặt, chỉ đọc). Bộ cài nhận diện được bản cài bằng script cũ
   (cùng thư mục gốc, cùng CLSID) nên nâng cấp thẳng lên được.
8. File bộ cài ra `dist\`, thêm `/dist` vào `.gitignore`. Không commit file `.exe`.

## File thay đổi
- `Cargo.toml`: `version = "1.0.0"`; `Cargo.lock` tự cập nhật bởi cargo.
- Mới `installer/evtyping.iss`: script Inno (chi tiết ở bước 2).
- Mới `installer/keyboard.ps1`: thêm/bỏ bàn phím EV-typing trong `Get/Set-WinUserLanguageList`
  (`-Add Vni,Telex` / `-Remove`). Tip string: `042A:{CLSID}{PROFILE}` (GUID viết hoa, có ngoặc nhọn).
  Được cài vào `{app}\keyboard.ps1` (ngoài thư mục phiên bản) để uninstaller gọi được.
- Mới `tools/build-installer.ps1`, `tools/verify-install.ps1`.
- Xoá `tools/install.ps1`, `tools/uninstall.ps1`.
- `.gitignore`: thêm `/dist`.
- `README.md`: viết lại toàn bộ (bước 5).
- `.plan/PLAN.md`: dòng "Cài đặt" trong Kiến trúc, mục lệnh, nhật ký quyết định, dòng task.

## Các bước (BUILD)
- [x] 1. Bump version `1.0.0`; `cargo build --release -p ev-tsf` vẫn qua.
- [x] 2. `installer/evtyping.iss`:
  - `#define AppVersion`/`BuildStamp` nhận từ `ISCC /D...` (mặc định đọc được khi chạy tay).
  - `[Setup]`: AppName `EV-typing`, AppPublisher `EV-typing`, AppId `{{6888E801-FC12-41E0-B50E-0EE5EA13FF25}` (giữ cố định mãi), `DefaultDirName={autopf}\EVtyping`,
    `DisableDirPage=yes`, `UninstallDisplayName=EV-typing`, `OutputDir=..\dist`,
    `OutputBaseFilename=EVtyping-Setup-{#AppVersion}`, các mục ở quyết định 3.
  - `[Files]`: `..\target\release\ev_tsf.dll` → `{app}\{#AppVersion}-{#BuildStamp}` với `ignoreversion uninsrestartdelete`
    (KHÔNG dùng cờ `regserver`, tự gọi regsvr32 trong `[Code]` để đúng thứ tự); `keyboard.ps1` → `{app}`.
  - `[Tasks]`: `kbvni` (checked), `kbtelex` (unchecked), nhóm "Add keyboards to Windows".
  - `[Code]`:
    - `CurStepChanged(ssPostInstall)`: icacls `{app}` cho `*S-1-15-2-1:(OI)(CI)(RX)`; tạo + ACL + integrity low cho
      `{commonappdata}\EVtyping` (y như install.ps1); `regsvr32 /s /u` DLL trong mọi thư mục con khác bản mới;
      `regsvr32 /s` bản mới, mã thoát ≠ 0 → báo lỗi và hủy (`Abort`); xoá thư mục cũ, thất bại thì
      `RestartReplace`/`DelayDeleteFile` từng file; gọi `keyboard.ps1 -Add ...` bằng `ExecAsOriginalUser`
      nếu có task.
    - `CurUninstallStepChanged(usUninstall)`: `keyboard.ps1 -Remove` (best-effort), `regsvr32 /s /u` mọi DLL
      dưới `{app}`; `usPostUninstall`: xoá thư mục cũ còn sót (delay nếu bị giữ), hỏi xoá cấu hình
      (`UninstallSilent` → giữ).
  - Kiểm tra cú pháp với bản Inno đã cài (`ISCC` báo lỗi rõ); nếu tên hàm khác ở Inno 7 thì theo tài liệu bản đó.
- [x] 3. `installer/keyboard.ps1`: append vào danh sách hiện có (không làm mất ngôn ngữ/bàn phím khác),
  `Set-WinUserLanguageList -Force`. Chạy thử `-Add Vni` rồi `-Remove` trên máy, xem lại danh sách.
- [x] 4. `tools/build-installer.ps1`: tìm `ISCC.exe` (PATH, `${env:ProgramFiles(x86)}\Inno Setup 7`, `$env:ProgramFiles\Inno Setup 7`,
  `$env:LOCALAPPDATA\Programs\Inno Setup 7`); không thấy thì in lệnh winget và thoát mã 1;
  `cargo build --release -p ev-tsf`; đọc version từ `Cargo.toml`; stamp = `Get-Date -Format yyyyMMddHHmmss`;
  `ISCC /DAppVersion=.. /DBuildStamp=.. installer\evtyping.iss`; in đường dẫn file ra. Không cần admin.
  `tools/verify-install.ps1`: in PASS/FAIL cho từng mục (xem Kế hoạch kiểm thử, mục V1–V7), thoát mã ≠ 0 nếu có FAIL.
  Thêm `/dist` vào `.gitignore`. Xoá 2 script cũ.
- [x] 5. README mới (tiếng Việt), các mục: tên + một câu mô tả; Features; Requirements (Windows 10/11 x64);
  Install (chạy setup, SmartScreen "More info > Run anyway", ô tick bàn phím, Win+Space); Typing (bảng VNI
  1–9, 0; bảng Telex hiện có; dấu kiểu mới, gõ lặp để hủy, từ không phải tiếng Việt giữ nguyên);
  Per-app Vietnamese/English (Alt+Z, mặc định English, `C:\ProgramData\EVtyping\config.toml`, đổi phím);
  Uninstall (Settings > Apps > EV-typing); Troubleshooting (bàn phím không hiện → đăng xuất/đăng nhập; app
  cần mở lại sau khi nâng cấp; app Win32 cũ không hỗ trợ); Building from source (cargo test, build-installer,
  ev-typetest, cấu trúc crate ngắn gọn); License MIT. Bỏ: link tài liệu thiết kế, "giai đoạn", ghi chú dev.
- [x] 6. Cập nhật `.plan/PLAN.md` (Kiến trúc: cài bằng bộ cài Inno; lệnh build-installer; nhật ký quyết định).
- [ ] 7. `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`;
  build bộ cài.
- [ ] 8. Chạy kiểm thử T1–T6 trên máy Đại Ca (cần Đại Ca bấm UAC), ghi kết quả vào Status.
- [ ] 9. Commit lên `task/installer` (không push).

## Kế hoạch kiểm thử
Tự động (`tools/verify-install.ps1`, chạy sau mỗi bước cài/gỡ, tham số `-ExpectInstalled` / `-ExpectRemoved`):
- V1 `HKLM\SOFTWARE\Classes\CLSID\{6887DDFF-...}\InprocServer32` trỏ tới file có thật, đúng bản mới nhất.
- V2 `HKLM\SOFTWARE\Microsoft\CTF\TIP\{6887DDFF-...}\LanguageProfile\0x0000042a` có 2 profile VNI, Telex.
- V3 Mục Uninstall (`HKLM\...\Uninstall\{AppId}_is1`) có DisplayName/DisplayVersion `1.0.0`.
- V4 ACL `C:\Program Files\EVtyping` có `S-1-15-2-1` RX; `C:\ProgramData\EVtyping` có Users + S-1-15-2-1 Modify,
  integrity Low.
- V5 Chỉ còn 1 thư mục phiên bản (hoặc thư mục cũ đã được hẹn xoá khi khởi động lại).
- V6 Danh sách ngôn ngữ người dùng có tip EV-typing theo task đã chọn.
- V7 (`-ExpectRemoved`) V1–V3, V6 đều không còn; `config.toml` vẫn còn nếu chọn giữ.

Kịch bản trên máy thật:
- T1 Cài lên bản cũ (đang cài bằng `install.ps1`): chạy `dist\EVtyping-Setup-1.0.0.exe /VERYSILENT /SUPPRESSMSGBOXES
  /NORESTART /TASKS="kbvni" /LOG=%TEMP%\evtyping-setup.log` bằng `Start-Process -Verb RunAs -Wait`, mã thoát 0;
  `verify-install.ps1 -ExpectInstalled` PASS; thư mục timestamp cũ bị gỡ đăng ký.
- T2 Gõ: mở Notepad mới, `cargo run -p ev-typetest -- --window "Notepad"` với VNI và Telex; Đại Ca gõ tay
  trong Notepad và Firefox; Alt+Z vẫn nhớ lựa chọn cũ (config không mất).
- T3 Nâng cấp khi DLL đang bị giữ: để Notepad mở, build lại (stamp mới), cài lại; không đòi khởi động lại,
  mã thoát 0, Settings > Apps chỉ có 1 mục EV-typing; Notepad mở mới gõ được; Notepad cũ không bị sập.
- T4 Gỡ từ Settings > Apps (Đại Ca bấm, chọn giữ cấu hình): `verify-install.ps1 -ExpectRemoved` PASS,
  bàn phím biến mất khỏi Win+Space; app đang mở không sập.
- T5 Cài lại bằng giao diện (không silent): đi qua các trang, ô tick bàn phím hoạt động, config cũ còn.
- T6 Gỡ im lặng `"{app}\unins000.exe" /VERYSILENT` mã thoát 0, rồi cài lại để Đại Ca dùng tiếp.
Cuối cùng: `cargo fmt --check`, `clippy -D warnings`, `cargo test` đều qua.

## Lệnh
- Test/lint/format: như `.plan/PLAN.md`.
- Bộ cài: `powershell -ExecutionPolicy Bypass -File tools\build-installer.ps1` → `dist\EVtyping-Setup-1.0.0.exe`.
- Kiểm tra: `powershell -ExecutionPolicy Bypass -File tools\verify-install.ps1 -ExpectInstalled`.

## Việc Đại Ca phải làm
1. Cài Inno Setup (một lần), trong PowerShell thường:
   ```powershell
   winget install --id JRSoftware.InnoSetup -e
   ```
   Thấy "Successfully installed". Kiểm tra: mở PowerShell mới, `Test-Path "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe"`
   hoặc `Test-Path "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe"` ra `True`. (BUILD có thể làm hộ qua Remote Control.)
2. Bấm "Yes" ở hộp UAC mỗi lần bộ cài/bộ gỡ chạy trong lúc kiểm thử.
3. T2/T4/T5: gõ thử và bấm gỡ/cài trong Settings như kịch bản.

## Rủi ro
- `Set-WinUserLanguageList` ghi đè cả danh sách: phải đọc rồi append, kiểm tra kỹ ở bước 3. Nếu chạy trong
  bộ cài không ổn định → bỏ task tự thêm bàn phím, giữ hướng dẫn add tay (báo lại Đại Ca).
- Gỡ đăng ký bản cũ trước khi đăng ký bản mới làm Windows tạm mất profile; trước nay không làm mất bàn phím
  đã add (cùng GUID), T1/T3 kiểm tra lại.
- Bộ cài chưa ký → SmartScreen cảnh báo; chấp nhận vì dùng cá nhân.
- Inno 7 có thể đổi tên hằng/hàm so với Inno 6; theo tài liệu bản cài được.

## Thực hiện
Chế độ A (theo quy trình dự án): thread BUILD dùng Sonnet, làm tuần tự; các bước đụng cùng file `.iss` và cần
máy thật, không chia nhóm song song được.

## Status
- Đại Ca duyệt 2026-12-15, yêu cầu README giữ tiếng Việt và làm luôn trong thread PLAN.
- Bước 7 xong: fmt/clippy/test qua; Inno Setup 6.7.3 (winget không có 7) ở %LOCALAPPDATA%\Programs\Inno Setup 6; ISCC 0 cảnh báo.
  Linker cảnh báo LNK4104 (Dll* exports nên PRIVATE), có từ trước, không chặn.
- T1 PASS: cài im lặng exit 0, gỡ 2 bản cũ (hẹn xoá khi khởi động lại), đăng ký 1.0.0-20261215225834. verify báo nhầm 2 FAIL ACL
  (Has-Sid không dịch được ALL APPLICATION PACKAGES) → đã sửa đọc theo SID, cần chạy lại.
- T2 chưa chạy được: máy đang khoá màn hình. Việc tiếp: Đại Ca mở khoá → chạy lại verify, T2–T6.
- 2026-12-15 BUILD xong, commit 5dbb514: T1, T3, T6, cài lại đều PASS (T2 gõ: Đại Ca xác nhận). Đã sửa thêm: DllUnregisterServer xoá key CTF\TIP\{CLSID}.
- Đại Ca yêu cầu thêm: giữ install.ps1/uninstall.ps1 làm dự phòng (uninstall.ps1 gọi unins000 nếu có); đổi tên file thành
  BareVItyping-Setup-<ver>.exe và uninstall-BareVItyping.exe (crate ev-uninstall, launcher gọi unins000.exe vì Inno không đổi tên được).
- 26bfbf7: đổi tên + script dự phòng, kiểm thử lại PASS. Review r1 PASS → merge vào main.
