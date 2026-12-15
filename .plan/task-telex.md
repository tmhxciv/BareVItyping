# Task telex: thêm kiểu gõ Telex, chọn VNI hoặc Telex

Nhánh: `task/telex` · Base commit: 3170f85 · Chế độ: A (BUILD Sonnet → REVIEW Opus, mỗi phase một thread)

## Mục tiêu
- Gõ Telex dùng hằng ngày được trong mọi app như VNI hiện nay. VNI vẫn là mặc định.
- Hai bộ gõ riêng trong danh sách bàn phím tiếng Việt của Windows: **EV-typing VNI** và **EV-typing Telex**
  (Đại Ca chọn 2026-12-15). Dùng bộ nào thì add bộ đó trong Settings, đổi bằng Win+Space như bàn phím thường.
- Alt+Z (bật/tắt theo app) dùng chung cho cả hai; ô báo hiện kèm kiểu gõ: "Tiếng Việt (Telex)" / "Tiếng Việt (VNI)" / "English".

## Ngoài phạm vi
- Phím tắt hay dòng cấu hình để đổi VNI/Telex (không cần: đổi bằng Win+Space giữa hai bộ gõ).
- `[` → ơ, `]` → ư; `w` tự thành ư ở mọi vị trí kiểu "simple telex"; tự khôi phục từ tiếng Anh bằng từ điển.
- Từ tiếng Anh có chữ lặp hợp lệ tiếng Việt (`pass` → `pas`, `office` → `ofice`, `mix` → `mĩ`) giữ hành vi Telex chuẩn
  như UniKey: gõ lặp để hủy dấu. Muốn gõ tiếng Anh thì Alt+Z hoặc Esc.

## Hiện trạng (đã kiểm tra 2026-12-15 bằng `cargo test` và example probe trong cloud)
- `ev-engine` đã có Telex (`InputMethod::Telex`, `Engine::action`, `horn`, `canonical_raw`), `tests/data/telex.txt`
  pass 21 ca. Lớp TSF luôn dùng `Config::default()` (VNI) ở `crates/ev-tsf/src/service.rs:65`.
- Lỗi Telex/VNI tìm thấy khi gõ thử (cột "nay" là kết quả hiện tại):

| Phím | Nay | Đúng | Nguyên nhân |
|---|---|---|---|
| `class`, `classs` | `clas` | `class`, `classs` | từ đã không phải tiếng Việt (`cl`) mà `ss` vẫn "hủy dấu" và khóa từ |
| `ww` / `www` | `uw` / `uww` | `w` / `ww` | hủy `ư` đứng riêng (từ `w`) không trả lại chữ `w` |
| `nguwoif`, VNI `ngu7oi2` | giữ nguyên phím | `người` | `ưo` + chữ sau không tự thành `ươ` |
| `muaw`, `chuaw` | giữ nguyên phím | `mưa`, `chưa` | `w` luôn chọn chữ cuối (`a` → `ă`) dù ra vần sai |
| `thuowr`, `huow`, VNI `thuo73` | giữ nguyên phím | `thuở`, `huơ`, `thuở` | `uo`+móc luôn thành `ươ`, không có `uơ` khi không có âm cuối |

## Quyết định
- D1. Một DLL, một CLSID, hai TSF profile dưới vi-VN: giữ `GUID_PROFILE` hiện tại cho VNI (bộ đang cài vẫn là VNI,
  chỉ đổi tên thành "EV-typing VNI"), thêm GUID mới cho Telex. Lý do: Đại Ca muốn hai bộ riêng; một DLL thì cài/gỡ như cũ.
- D2. Text service biết kiểu gõ từ profile đang bật: đọc lúc `Activate` bằng
  `ITfInputProcessorProfileMgr::GetActiveProfile(GUID_TFCAT_TIP_KEYBOARD)`, và nghe đổi profile bằng
  `ITfActiveLanguageProfileNotifySink::OnActivated` (TSF không gọi Deactivate/Activate khi đổi giữa hai profile
  của cùng một text service). Khi đổi: commit từ đang gõ rồi `engine.set_config(...)`.
- D3. Sửa lỗi ở bảng trên ngay trong `ev-engine`, áp dụng cho cả VNI lẫn Telex (sửa chung một chỗ).

## Các file thay đổi
- `crates/ev-engine/src/lib.rs`: `apply` (:283), `horn` (:335), `composed` (:235), `commit` (:194).
- `crates/ev-engine/tests/data/telex.txt`, `vni.txt`: thêm ca.
- `crates/ev-tsf/src/globals.rs`: giữ `GUID_PROFILE` (đổi tên thành `GUID_PROFILE_VNI`), thêm `GUID_PROFILE_TELEX`
  (GUID mới, sinh ngẫu nhiên), tên hiển thị `"EV-typing VNI"` / `"EV-typing Telex"`; hàm `method_for_profile(&GUID)`.
- `crates/ev-tsf/src/register.rs`: `register` gọi `RegisterProfile` cho cả hai profile; `unregister` gỡ cả hai.
- `crates/ev-tsf/src/service.rs`: thêm `ITfActiveLanguageProfileNotifySink` vào `#[implement]`, advise/unadvise qua
  `ITfSource` cạnh thread-mgr sink (Activate :253, Deactivate :274, cookie riêng). `OnActivated(clsid, profile, active)`:
  nếu `clsid == CLSID_TEXT_SERVICE && active` → `commit_pending()` rồi đặt kiểu gõ. Trong `Activate` đọc profile đang bật.
  `toggle` (:135) hiện tên kiểu gõ. Bật cờ feature `Win32_UI_TextServices` nếu thiếu interface (Cargo.toml).
- `tools/install.ps1`, `uninstall.ps1`: không cần đổi (regsvr32 gọi `register`/`unregister`); kiểm tra lại khi chạy.
- `crates/ev-typetest/src/main.rs`: `ensure_ev_typing` (:252) thử `a1` rồi `as` (Telex) đều ra `á`; thêm cờ `--telex`
  dùng bộ ca Telex có sẵn (`DEFAULT_TELEX_CASES`), sửa thông báo lỗi.
- `README.md`: mục chọn kiểu gõ, bảng phím Telex ngắn.

## Các bước (mỗi bước test riêng rồi tick)
1. [x] Thêm các ca hỏng ở bảng trên vào `telex.txt`/`vni.txt` (dự kiến fail). Thêm cả ca Telex thường dùng để khóa
   hành vi: `wf ừ`, `uw ư`, `ow ơ`, `quoocs quốc`, `giuwax giữa`, `gif gì`, `DDuwowngf Đường`, `VIEEJT NAM VIỆT NAM`,
   `nuwowcs nước`, `luaatj luật`, `thuongw thương`, `ddoongf đồng`, `khuyeen khuyên`, `nguyeenx nguyễn`, `cuar của`,
   `tuyeetj tuyệt`, `qusa quá`, `rawngf rằng`, `hoawcj hoặc`, `text text`, `next next`, `hello hello`,
   `google google`, `pass pas`, `tieengs< tiến`, `tieengs~ tieengs`. Test: `cargo test -p ev-engine --test typing`.
2. [x] Lỗi `class`: trong `apply`, nếu `showing_raw()` đúng trước khi nhận phím (từ đã không còn là tiếng Việt và
   spell_check bật) thì chỉ `push` phím như chữ thường, không biến đổi, không `undo`. Spell_check tắt: giữ như cũ.
3. [x] Lỗi `ww`: trong `set_mark`/`horn`, khi hủy móc của chữ `ư` sinh ra từ `w` đứng riêng (Telex, chữ đó do `w` tạo),
   thay chữ đó bằng chữ `w` (giữ hoa/thường) và khóa từ, thay vì thêm `w` sau `u`. Cách gợi ý: khi hủy, nếu ký tự raw
   tương ứng là `w` thì đổi `base` về `w`. Ca: `ww w`, `www ww`, `Ww W`.
4. [x] `ưo` → `ươ`: cuối `apply`, nếu có cặp `u`(Horn) + `o`(None) liền nhau và sau `o` còn chữ (hoặc đã có dấu thanh)
   thì đặt `o` thành Horn. Không áp dụng với `qu`. Ca: `nguwoif người`, `ngu7oi2 người`, `tu7o7ng2 tường` vẫn đúng.
5. [x] `horn` chọn đích theo vần: thử lần lượt (a) cặp `uo`, (b) chữ o/u/(a nếu Telex) cuối cùng, (c) các chữ o/u/a
   trước đó; lấy ứng viên đầu tiên mà `parse(...).prefix_ok`; không có ứng viên nào hợp lệ thì giữ như nay (chữ cuối).
   Ca: `muaw mưa`, `chuaw chưa`, `hoawcj hoặc`, `mua7 mưa`, `chua7 chưa`.
6. [x] `ươ` cuối từ → `uơ`: tách hàm `effective_letters()` dùng trong `composed()`/`commit()`: nếu từ kết thúc bằng
   `ươ`, có dấu thanh hoặc đang commit, `parse` của bản `ươ` không `complete_ok` mà bản `uơ` thì `complete_ok`,
   thì dùng `uơ`. `backspace`/`canonical_raw` vẫn dựa trên `letters` gốc. Ca: `thuowr thuở`, `huow huơ`,
   `thuo73 thuở`, `thuowng thương`, `nguwowif người`.
   Sau bước 2-6: `cargo test -p ev-engine` (gồm proptest). Nếu ca cũ nào đổi kết quả thì dừng, ghi vào Status, hỏi.
7. [x] `ev-tsf` globals.rs + register.rs: hai profile như mục file. Test: `cargo build --release -p ev-tsf` (máy Đại Ca).
8. [x] `ev-tsf` service.rs: đọc profile lúc Activate, `ITfActiveLanguageProfileNotifySink`, OSD Alt+Z hiện kiểu gõ.
   Test: build như trên; `cargo clippy -p ev-tsf`.
9. [x] `ev-typetest`: như mục file. Build: `cargo build -p ev-typetest`.
10. [x] README + `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`.
11. [ ] Cài lên máy và gõ thử (Đại Ca làm, xem dưới). Ghi kết quả vào Status.

## Lệnh kiểm tra
- `cargo test` · `cargo fmt --all -- --check` · `cargo clippy --workspace --all-targets -- -D warnings`
- Cloud chạy được test `ev-engine`, `ev-config`; build `ev-tsf`/`ev-typetest` phải chạy trên Windows của Đại Ca.

## Cách làm việc với máy Đại Ca (rút từ các giai đoạn trước)
- Viết và test engine/config trong cloud, chép sang `/mnt/project-files/EVtyping/`, rồi `device_commit_files`
  vào `D:\codeproject\EVtyping` (stage trước để lấy mtime; chỉ dùng được khi KHÔNG có Remote Control đang chạy).
- Dùng Remote Control để `cargo build/test`, cài DLL và `git commit` trên máy. Commit cần Đại Ca đồng ý trong thread.
- Đừng dán tarball base64 vào lệnh Remote Control (đã từng bị hỏng).

## Đại Ca cần làm sau BUILD
1. Mở PowerShell **Run as Administrator** tại `D:\codeproject\EVtyping`, chạy:
   `powershell -ExecutionPolicy Bypass -File tools\install.ps1 -SkipBuild` (sau khi BUILD đã build release).
   Thấy báo cài xong là được; lỗi "file in use" thì đăng xuất/đăng nhập lại rồi chạy lại.
2. Mở Settings > Time & language > Language & region > Tiếng Việt > (…) Language options > Keyboards > Add a keyboard
   > **EV-typing Telex**. Bộ cũ giờ tên **EV-typing VNI** (tên cũ vẫn hiện thì đăng xuất/đăng nhập lại).
   Không thấy EV-typing Telex trong danh sách: báo Đệ.
3. Mở Notepad, Win+Space chọn EV-typing Telex, gõ `tieengs Vieejt` → phải ra `tiếng Việt`. Bấm Alt+Z hai lần, ô báo phải có "(Telex)".
4. Win+Space sang EV-typing VNI, gõ `tie6ng1` → `tiếng`. Không dùng bộ nào thì Remove bộ đó trong Settings.

## Tiêu chí xong
- Mọi ca trong `telex.txt`, `vni.txt` pass; proptest pass; fmt/clippy sạch.
- Trên máy Đại Ca: có hai bộ gõ EV-typing VNI và EV-typing Telex; Telex gõ đúng trong Notepad, Firefox, VS Code;
  đổi bằng Win+Space có hiệu lực ngay, cả khi đang gõ dở một từ (từ dở được commit);
  VNI không đổi hành vi (ca cũ vẫn pass, `ev-typetest` mặc định pass).

## Rủi ro
- Bước 2 đổi hành vi khi spell_check bật cho mọi từ không phải tiếng Việt: kiểm tra kỹ ca VNI (`h264`, `ca2c`, `a11`).
- Bước 4-6 động vào `ươ`, dễ ảnh hưởng `backspace_removes_last_char` (proptest): chạy đủ proptest.
- `set_config` reset từ đang gõ: luôn `commit_pending()` trước.
- Một số app có thể không gọi `OnActivated` khi đổi profile: lúc đó đọc lại `GetActiveProfile` trong `OnSetFocus`
  (thread-mgr) làm dự phòng. Ghi lại app nào gặp vào Status.
- Đổi tên profile VNI có thể cần đăng xuất mới thấy; GUID giữ nguyên nên Đại Ca không phải add lại bộ VNI.

## Ghi chú khi BUILD (2026-12-15)
- Bước 5: chọn đích của `w`/`7` bằng cờ mới `Parsed::marks_ok` (vần phải khớp đúng dấu phụ trong `NUCLEI`),
  vì `prefix_ok` bỏ dấu phụ nên `muă` vẫn "hợp lệ". Ứng viên đã có dấu đó thì là gõ lặp → hủy.
- Bước 3: dùng trường `Engine::w_letter` (vị trí chữ `ư` do `w` đứng riêng tạo ra) thay vì dò raw.
- Bước 6: `effective_letters()` cũng dùng trong `backspace` (khi có dấu thanh) để sửa đúng chữ đang hiện.
  Hai proptest so sánh qua `norm()` coi `uơ`/`ươ` cuối từ là như nhau, vì lúc chưa có dấu thanh màn hình
  hiện `thươ` còn commit ra `thuơ` (đúng như kế hoạch).
- Bước 9: `ev-typetest --telex` thử `as`, không có cờ thì thử `a1` (mỗi chế độ chỉ chấp nhận đúng bộ gõ của nó,
  nên Win+Space tự chuyển tới đúng bộ). Thêm `DEFAULT_TELEX_CASES` (trước chưa có).
- `cargo check/clippy --target x86_64-pc-windows-msvc` chạy được trong cloud (đã kiểm tra `ev-tsf`, `ev-typetest`).

## Status
- Phase: BUILD. Bước 1-10 xong trong cloud; đang chép sang máy và chạy lại trên Windows.
- Lần kiểm tra cuối (cloud): `cargo test` pass, `cargo fmt --all -- --check` sạch, clippy `-D warnings` sạch
  (Linux cho engine/config, target windows-msvc cho ev-tsf/ev-typetest).
- Bước tiếp theo: trên máy Đại Ca chạy `cargo test`, `cargo build --release -p ev-tsf`, commit; rồi bước 11 (Đại Ca cài và gõ thử).
