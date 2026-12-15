# Review r1: telex   Verdict: PASS
Reviewed: 3170f85..36bf208 (sửa nhỏ trong review: commit kế tiếp trên `task/telex`)

## Đã kiểm tra
- Đọc plan `task-telex.md` và toàn bộ diff (13 file). Đủ bước 1-10, đúng quyết định D1-D3.
- Chạy lại trong cloud: `cargo test` (proptest thêm 20000 ca) pass, `cargo fmt --all -- --check` sạch,
  `cargo clippy --workspace --all-targets -- -D warnings` sạch, clippy `-p ev-tsf -p ev-typetest --target x86_64-pc-windows-msvc` sạch.
- Gõ thử bằng example `thu` (Telex + VNI) ngoài bộ test, đều đúng: `tuowi` tươi, `huowu`/`huwou` hươu, `ruowuj`/`ruouwj` rượu,
  `quawng` quăng, `khoawn` khoăn, `hoawngx` hoẵng, `luawj` lựa, `thuowfng` thường, `tuwowngr` tưởng, `suwongs` sướng,
  `MUAW` MƯA, `THUOWR` THUỞ, `tww` tw, `ddowif` đời, `ups` úp; VNI `huo7ng` hương, `mu7a` mưa, `qua8ng` quăng,
  `u7o7c1` ước, `ca2c`, `h264`, `a11` → a1 như cũ.
- TSF: hai profile đăng ký/gỡ đúng; `ITfActiveLanguageProfileNotifySink` advise/unadvise qua `ITfSource` của thread mgr,
  cookie riêng; `set_method` commit từ đang gõ trước khi `set_config`; dự phòng `sync_profile` trong `OnSetFocus`.

## Findings
| # | Severity | path:line | Problem | Expected fix | How to check | Status |
|---|---|---|---|---|---|---|
| 1 | minor | crates/ev-engine/tests/typing.rs:142 | `norm()` coi mọi `uơ` là `ươ` ở bất kỳ vị trí nào, nên proptest không bắt được lỗi hiện `thuờng` thay vì `thường` giữa từ. | Chỉ chuẩn hoá khi `ơ` là chữ cuối (đúng phạm vi bước 6). | `PROPTEST_CASES=20000 cargo test -p ev-engine` pass | Đã sửa trong review |
| 2 | minor (không sửa) | crates/ev-tsf/src/service.rs:469 | `OnSetFocus` gọi `CoCreateInstance` + `GetActiveProfile` mỗi lần đổi focus. Rẻ, không thấy vấn đề. | Để nguyên; nếu sau này thấy chậm thì giữ sẵn `ITfInputProcessorProfileMgr` trong `TextService`. | — | Ghi nhận |
| 3 | minor (không sửa) | crates/ev-engine/src/lib.rs:253 | Gõ dấu thanh trước âm cuối (`thuowfng`) thì lúc chưa có `ng` màn hình hiện `thuờ` rồi mới thành `thường`. Kết quả cuối đúng, đúng như bước 6 đã định. | Không cần sửa. Nếu Đại Ca thấy khó chịu khi gõ thì chỉ đổi sang `uơ` lúc commit. | Gõ thử `thuowfng` trong Notepad | Ghi nhận |
| 4 | minor (không sửa) | crates/ev-engine/src/lib.rs:470 | Ca vô nghĩa `waw` ra `wa` (chữ `ư` do `w` tạo bị hủy). Không phải từ tiếng Việt, không ảnh hưởng. | Không cần. | — | Ghi nhận |

## Còn lại
- Bước 11 (Đại Ca cài và gõ thử trên máy) chưa làm: xem mục "Đại Ca cần làm sau BUILD" trong `task-telex.md`.

## Mô tả thay đổi (nháp, để merge `task/telex` vào `main` khi Đại Ca đồng ý)

**Add Telex keyboard and fix Telex/VNI engine cases**

- Register two keyboards under Vietnamese from one DLL: "EV-typing VNI" (existing profile GUID, so the installed
  keyboard stays VNI) and "EV-typing Telex" (new GUID). The text service reads the active profile on `Activate`,
  listens with `ITfActiveLanguageProfileNotifySink`, and re-checks on focus change; a half-typed word is committed
  before switching. The Alt+Z notice now shows the method ("Tiếng Việt (VNI)" / "Tiếng Việt (Telex)").
- Engine fixes (both methods): words that are already not Vietnamese are typed as is (`class`); `ww` gives back `w`;
  `ưo` followed by more letters or a tone becomes `ươ` (`nguwoif`, `ngu7oi2` → người); the horn/breve key picks
  the vowel that keeps a valid syllable (`muaw` → mưa); a word-final `ươ` with a tone or at commit is written `uơ`
  (`thuowr` → thuở, `huow` → huơ).
- `ev-typetest --telex` probes with `as` and runs built-in Telex cases.
- Tests: new cases in `telex.txt` and `vni.txt`; proptests compare word-final `uơ`/`ươ` as equal.
- README: section on VNI/Telex keyboards with a short Telex key table.
