# Task telex: thêm kiểu gõ Telex, chọn VNI hoặc Telex

Nhánh: `task/telex` · Base commit: 3170f85 · Chế độ: A (BUILD Sonnet → REVIEW Opus, mỗi phase một thread)

## Mục tiêu
- Gõ Telex dùng hằng ngày được trong mọi app như VNI hiện nay. VNI vẫn là mặc định.
- Đại Ca chọn kiểu gõ trong `C:\ProgramData\EVtyping\config.toml`: `input_method = "vni"` hoặc `"telex"`.
  Áp dụng chung cho mọi app (không theo từng app).
- Alt+Z hiện kèm kiểu gõ: "Tiếng Việt (Telex)" / "Tiếng Việt (VNI)" / "English".

## Ngoài phạm vi
- Phím tắt đổi VNI/Telex (chờ Đại Ca chọn trên thẻ quyết định; nếu chọn, thêm bước 6b bên dưới).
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
- D1. Kiểu gõ là cấu hình chung trong `config.toml` (khóa `input_method`), mặc định `vni`; giá trị lạ → `vni`.
  Lý do: chọn một lần, ít code, cùng chỗ với cấu hình đang có.
- D2. Đổi kiểu gõ có hiệu lực khi đổi ô nhập liệu/app (lúc `appconfig::refresh()` chạy), không cần mở lại app.
  Lý do: refresh đã chạy ở `Activate` và `OnSetFocus` (service.rs:257, :404).
- D3. Sửa lỗi ở bảng trên ngay trong `ev-engine`, áp dụng cho cả VNI lẫn Telex (sửa chung một chỗ).

## Các file thay đổi
- `crates/ev-engine/src/lib.rs`: `apply` (:283), `horn` (:335), `composed` (:235), `commit` (:194).
- `crates/ev-engine/tests/data/telex.txt`, `vni.txt`: thêm ca.
- `crates/ev-config/src/lib.rs`: `Settings` (:92) thêm `input_method`; `parse`, `to_text` (:148), test `round_trip`, `lenient`.
  `ev-config` thêm phụ thuộc `ev-engine` (path) để dùng `ev_engine::InputMethod`, hoặc giữ enum riêng
  `Method { Vni, Telex }` rồi đổi ở ev-tsf. Chọn: dùng `ev_engine::InputMethod` (một enum duy nhất).
- `crates/ev-tsf/src/appconfig.rs`: thêm `pub fn input_method() -> InputMethod` (đọc từ `STATE`, sau `refresh()`).
- `crates/ev-tsf/src/service.rs`: hàm `sync_method()` gọi `engine.set_config(...)` khi kiểu gõ khác hiện tại và không
  đang gõ dở; gọi sau `refresh()` trong `Activate` (:257) và `OnSetFocus` (:404). `toggle` (:135) hiện tên kiểu gõ.
- `crates/ev-typetest/src/main.rs`: `ensure_ev_typing` (:252) thử `a1` rồi `as` (Telex) đều ra `á`; thêm cờ `--telex`
  dùng bộ ca Telex có sẵn (`DEFAULT_TELEX_CASES`), sửa thông báo lỗi.
- `README.md`: mục chọn kiểu gõ, bảng phím Telex ngắn.

## Các bước (mỗi bước test riêng rồi tick)
1. [ ] Thêm các ca hỏng ở bảng trên vào `telex.txt`/`vni.txt` (dự kiến fail). Thêm cả ca Telex thường dùng để khóa
   hành vi: `wf ừ`, `uw ư`, `ow ơ`, `quoocs quốc`, `giuwax giữa`, `gif gì`, `DDuwowngf Đường`, `VIEEJT NAM VIỆT NAM`,
   `nuwowcs nước`, `luaatj luật`, `thuongw thương`, `ddoongf đồng`, `khuyeen khuyên`, `nguyeenx nguyễn`, `cuar của`,
   `tuyeetj tuyệt`, `qusa quá`, `rawngf rằng`, `hoawcj hoặc`, `text text`, `next next`, `hello hello`,
   `google google`, `pass pas`, `tieengs< tiến`, `tieengs~ tieengs`. Test: `cargo test -p ev-engine --test typing`.
2. [ ] Lỗi `class`: trong `apply`, nếu `showing_raw()` đúng trước khi nhận phím (từ đã không còn là tiếng Việt và
   spell_check bật) thì chỉ `push` phím như chữ thường, không biến đổi, không `undo`. Spell_check tắt: giữ như cũ.
3. [ ] Lỗi `ww`: trong `set_mark`/`horn`, khi hủy móc của chữ `ư` sinh ra từ `w` đứng riêng (Telex, chữ đó do `w` tạo),
   thay chữ đó bằng chữ `w` (giữ hoa/thường) và khóa từ, thay vì thêm `w` sau `u`. Cách gợi ý: khi hủy, nếu ký tự raw
   tương ứng là `w` thì đổi `base` về `w`. Ca: `ww w`, `www ww`, `Ww W`.
4. [ ] `ưo` → `ươ`: cuối `apply`, nếu có cặp `u`(Horn) + `o`(None) liền nhau và sau `o` còn chữ (hoặc đã có dấu thanh)
   thì đặt `o` thành Horn. Không áp dụng với `qu`. Ca: `nguwoif người`, `ngu7oi2 người`, `tu7o7ng2 tường` vẫn đúng.
5. [ ] `horn` chọn đích theo vần: thử lần lượt (a) cặp `uo`, (b) chữ o/u/(a nếu Telex) cuối cùng, (c) các chữ o/u/a
   trước đó; lấy ứng viên đầu tiên mà `parse(...).prefix_ok`; không có ứng viên nào hợp lệ thì giữ như nay (chữ cuối).
   Ca: `muaw mưa`, `chuaw chưa`, `hoawcj hoặc`, `mua7 mưa`, `chua7 chưa`.
6. [ ] `ươ` cuối từ → `uơ`: tách hàm `effective_letters()` dùng trong `composed()`/`commit()`: nếu từ kết thúc bằng
   `ươ`, có dấu thanh hoặc đang commit, `parse` của bản `ươ` không `complete_ok` mà bản `uơ` thì `complete_ok`,
   thì dùng `uơ`. `backspace`/`canonical_raw` vẫn dựa trên `letters` gốc. Ca: `thuowr thuở`, `huow huơ`,
   `thuo73 thuở`, `thuowng thương`, `nguwowif người`.
   Sau bước 2-6: `cargo test -p ev-engine` (gồm proptest). Nếu ca cũ nào đổi kết quả thì dừng, ghi vào Status, hỏi.
7. [ ] `ev-config`: thêm `input_method: InputMethod` vào `Settings` (mặc định Vni), đọc `input_method = "telex"`
   (không phân biệt hoa thường), ghi ra kèm comment `# Kieu go: "vni" hoac "telex"`. Test round-trip + lenient.
   Test: `cargo test -p ev-config`.
8. [ ] `ev-tsf`: `appconfig::input_method()`; `sync_method()` trong service.rs như mục file; OSD Alt+Z hiện
   "Tiếng Việt (Telex)"/"Tiếng Việt (VNI)". Test: `cargo build --release -p ev-tsf` (trên máy Đại Ca).
9. [ ] `ev-typetest`: như mục file. Build: `cargo build -p ev-typetest`.
10. [ ] README + `cargo fmt --all`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test`.
11. [ ] Cài lên máy và gõ thử (Đại Ca làm, xem dưới). Ghi kết quả vào Status.

(6b, chỉ khi Đại Ca chọn phím tắt: thêm `method_key` vào `Settings` + `PreserveKey` thứ hai với GUID mới trong globals.rs,
bấm thì đảo VNI/Telex, ghi file, OSD báo kiểu gõ mới.)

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
2. Mở `C:\ProgramData\EVtyping\config.toml` bằng Notepad (Administrator nếu không lưu được), sửa thành
   `input_method = "telex"`, lưu.
3. Bấm sang Notepad (hoặc click ô khác), gõ `tieengs Vieejt` → phải ra `tiếng Việt`. Bấm Alt+Z hai lần, ô báo phải có "(Telex)".
4. Muốn quay về VNI: sửa lại `input_method = "vni"`.

## Tiêu chí xong
- Mọi ca trong `telex.txt`, `vni.txt` pass; proptest pass; fmt/clippy sạch.
- Trên máy Đại Ca: Telex gõ đúng trong Notepad, Firefox, VS Code; đổi `input_method` có hiệu lực sau khi đổi ô/app;
  VNI không đổi hành vi (ca cũ vẫn pass, `ev-typetest` mặc định pass).

## Rủi ro
- Bước 2 đổi hành vi khi spell_check bật cho mọi từ không phải tiếng Việt: kiểm tra kỹ ca VNI (`h264`, `ca2c`, `a11`).
- Bước 4-6 động vào `ươ`, dễ ảnh hưởng `backspace_removes_last_char` (proptest): chạy đủ proptest.
- `set_config` reset từ đang gõ: chỉ gọi khi `!is_composing()` (sau `commit_pending`).

## Status
- Phase: PLAN xong, chờ Đại Ca duyệt. Bước hiện tại: chưa bắt đầu BUILD.
- Lần kiểm tra cuối: `cargo test -p ev-engine` pass ở base (cloud, 2026-12-15).
- Bước tiếp theo: BUILD bước 1.
