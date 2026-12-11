//! Engine gõ tiếng Việt cho EV-typing.
//!
//! Engine nhận từng phím của từ đang gõ và trả về nội dung cần hiển thị trong vùng composition.
//! Nó không biết gì về Windows: lớp TSF chỉ việc chuyển phím vào và hiển thị kết quả ra.
//!
//! ```
//! use ev_engine::{Config, Engine, KeyResult};
//!
//! let mut e = Engine::new(Config::default()); // VNI, dấu kiểu mới, có kiểm tra chính tả
//! for k in "tie6ng1".chars() {
//!     e.key(k);
//! }
//! assert_eq!(e.display(), "tiếng");
//! assert_eq!(e.key(' '), KeyResult::Commit("tiếng".into()));
//! ```

mod chars;
mod syllable;

pub use chars::{Mark, Tone};
pub use syllable::{Letter, ToneStyle};

use chars::{accepts, compose, is_vowel};
use syllable::{parse, tone_position, Parsed};

/// Kiểu gõ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum InputMethod {
    #[default]
    Vni,
    Telex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    pub method: InputMethod,
    pub tone_style: ToneStyle,
    /// Khi bật: từ không phải tiếng Việt được trả về đúng các phím đã gõ.
    pub spell_check: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            method: InputMethod::Vni,
            tone_style: ToneStyle::New,
            spell_check: true,
        }
    }
}

/// Kết quả xử lý một phím.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyResult {
    /// Phím thuộc từ đang gõ; vùng composition giờ hiển thị chuỗi này (rỗng = kết thúc composition).
    Composing(String),
    /// Phím kết thúc từ: commit chuỗi này, rồi cho phím đi tiếp vào ứng dụng.
    Commit(String),
    /// Engine không xử lý phím này; cho phím đi thẳng vào ứng dụng.
    Pass,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Letter,
    Tone(Tone),
    ClearTone,
    Mark(Mark),
    /// VNI 7 / Telex w: móc cho o, u (Telex thêm trăng cho a), "uo" thành "ươ".
    Horn,
    /// Telex aa, ee, oo.
    DoubleHat,
    /// Telex dd.
    Dyet,
}

#[derive(Clone, Debug)]
pub struct Engine {
    cfg: Config,
    letters: Vec<Letter>,
    tone: Tone,
    /// Các phím đã gõ cho từ hiện tại (sau khi sửa bằng Backspace thì là chuỗi phím tương đương).
    raw: String,
    /// Người dùng đã gõ lặp để hủy dấu hoặc bấm Esc: phần còn lại của từ gõ nguyên văn.
    locked: bool,
    /// Từ đã bị sửa bằng Backspace: luôn hiển thị dạng tiếng Việt, không khôi phục phím gốc.
    edited: bool,
    /// Sau Backspace, giữ dấu thanh ở chữ cũ cho tới khi gõ phím tiếp theo.
    tone_pin: Option<usize>,
}

impl Engine {
    pub fn new(cfg: Config) -> Self {
        Engine {
            cfg,
            letters: Vec::new(),
            tone: Tone::None,
            raw: String::new(),
            locked: false,
            edited: false,
            tone_pin: None,
        }
    }

    pub fn config(&self) -> Config {
        self.cfg
    }

    /// Đổi cấu hình; từ đang gõ (nếu có) bị bỏ, nên gọi `commit` trước.
    pub fn set_config(&mut self, cfg: Config) {
        self.cfg = cfg;
        self.reset();
    }

    pub fn is_composing(&self) -> bool {
        !self.letters.is_empty()
    }

    /// Các phím gốc của từ đang gõ.
    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Phím này có thuộc về từ không (chữ cái; với VNI thêm chữ số khi đang gõ dở một từ).
    pub fn is_word_key(&self, ch: char) -> bool {
        ch.is_ascii_alphabetic()
            || (self.cfg.method == InputMethod::Vni && ch.is_ascii_digit() && self.is_composing())
    }

    /// Xử lý một ký tự người dùng gõ (đã qua bố cục bàn phím, không kèm Ctrl/Alt).
    pub fn key(&mut self, ch: char) -> KeyResult {
        if self.is_word_key(ch) {
            self.apply(ch);
            KeyResult::Composing(self.display())
        } else if self.is_composing() {
            KeyResult::Commit(self.commit())
        } else {
            KeyResult::Pass
        }
    }

    /// Xóa một ký tự hiển thị của từ đang gõ.
    pub fn backspace(&mut self) -> KeyResult {
        if !self.is_composing() {
            return KeyResult::Pass;
        }
        if self.showing_raw() {
            let mut raw = std::mem::take(&mut self.raw);
            raw.pop();
            self.reset();
            for c in raw.chars() {
                self.apply(c);
            }
        } else {
            let pos = self
                .tone_pin
                .or_else(|| tone_position(&self.letters, &self.parsed(), self.cfg.tone_style));
            self.letters.pop();
            self.tone_pin = pos.filter(|&i| self.letters.get(i).is_some_and(|l| is_vowel(l.base)));
            // Xóa đúng chữ mang dấu thanh thì dấu thanh mất theo; hết nguyên âm cũng vậy.
            if pos == Some(self.letters.len()) || !self.letters.iter().any(|l| is_vowel(l.base)) {
                self.tone = Tone::None;
            }
            if self.letters.is_empty() {
                self.reset();
            } else {
                self.edited = true;
                self.raw = self.canonical_raw();
            }
        }
        KeyResult::Composing(self.display())
    }

    /// Esc: trả từ đang gõ về đúng các phím đã gõ, phần còn lại của từ gõ nguyên văn.
    pub fn escape(&mut self) -> KeyResult {
        if !self.is_composing() {
            return KeyResult::Pass;
        }
        self.letters = self
            .raw
            .chars()
            .map(|c| Letter {
                base: c.to_ascii_lowercase(),
                mark: Mark::None,
                upper: c.is_uppercase(),
            })
            .collect();
        self.tone = Tone::None;
        self.locked = true;
        KeyResult::Composing(self.display())
    }

    /// Kết thúc từ (dấu cách, click chuột, đổi ô nhập liệu...): trả về chuỗi cần giữ lại.
    pub fn commit(&mut self) -> String {
        let text =
            if self.cfg.spell_check && !self.locked && !self.edited && !self.parsed().complete_ok {
                self.raw.clone()
            } else {
                self.composed()
            };
        self.reset();
        text
    }

    pub fn reset(&mut self) {
        self.letters.clear();
        self.tone = Tone::None;
        self.raw.clear();
        self.locked = false;
        self.edited = false;
        self.tone_pin = None;
    }

    /// Nội dung vùng composition hiện tại.
    pub fn display(&self) -> String {
        if self.showing_raw() {
            self.raw.clone()
        } else {
            self.composed()
        }
    }

    fn showing_raw(&self) -> bool {
        self.cfg.spell_check
            && !self.locked
            && !self.edited
            && self.is_composing()
            && !self.parsed().prefix_ok
    }

    fn parsed(&self) -> Parsed {
        parse(&self.letters, self.tone)
    }

    fn composed(&self) -> String {
        let pos = self
            .tone_pin
            .or_else(|| tone_position(&self.letters, &self.parsed(), self.cfg.tone_style));
        self.letters
            .iter()
            .enumerate()
            .map(|(i, l)| {
                let tone = if Some(i) == pos {
                    self.tone
                } else {
                    Tone::None
                };
                compose(l.base, l.mark, tone, l.upper)
            })
            .collect()
    }

    fn action(&self, k: char) -> Action {
        match self.cfg.method {
            InputMethod::Vni => match k {
                '1' => Action::Tone(Tone::Sac),
                '2' => Action::Tone(Tone::Huyen),
                '3' => Action::Tone(Tone::Hoi),
                '4' => Action::Tone(Tone::Nga),
                '5' => Action::Tone(Tone::Nang),
                '0' => Action::ClearTone,
                '6' => Action::Mark(Mark::Hat),
                '7' => Action::Horn,
                '8' => Action::Mark(Mark::Breve),
                '9' => Action::Mark(Mark::Bar),
                _ => Action::Letter,
            },
            InputMethod::Telex => match k {
                's' => Action::Tone(Tone::Sac),
                'f' => Action::Tone(Tone::Huyen),
                'r' => Action::Tone(Tone::Hoi),
                'x' => Action::Tone(Tone::Nga),
                'j' => Action::Tone(Tone::Nang),
                'z' => Action::ClearTone,
                'w' => Action::Horn,
                'a' | 'e' | 'o' => Action::DoubleHat,
                'd' => Action::Dyet,
                _ => Action::Letter,
            },
        }
    }

    fn apply(&mut self, ch: char) {
        self.tone_pin = None;
        self.raw.push(ch);
        let k = ch.to_ascii_lowercase();
        let upper = ch.is_uppercase();
        if self.locked {
            self.push(k, upper);
            return;
        }
        match self.action(k) {
            Action::Letter => self.push(k, upper),
            Action::Tone(t) => {
                if !self.has_vowel() {
                    self.push(k, upper);
                } else if self.tone == t {
                    self.undo(k, upper);
                    self.tone = Tone::None;
                } else {
                    self.tone = t;
                }
            }
            Action::ClearTone => {
                if self.tone != Tone::None {
                    self.tone = Tone::None;
                } else if self.letters.iter().any(|l| l.mark != Mark::None) {
                    self.letters.iter_mut().for_each(|l| l.mark = Mark::None);
                } else {
                    self.push(k, upper);
                }
            }
            Action::Mark(mark) => {
                let target = self
                    .letters
                    .iter()
                    .rposition(|l| accepts(l.base, mark) && (l.base != 'd' || mark == Mark::Bar));
                self.set_mark(target, mark, k, upper);
            }
            Action::DoubleHat => match self.letters.iter().rposition(|l| l.base == k) {
                Some(i) => self.set_mark(Some(i), Mark::Hat, k, upper),
                None => self.push(k, upper),
            },
            Action::Dyet => {
                if self.letters.first().is_some_and(|l| l.base == 'd') {
                    self.set_mark(Some(0), Mark::Bar, k, upper);
                } else {
                    self.push(k, upper);
                }
            }
            Action::Horn => self.horn(k, upper),
        }
    }

    fn horn(&mut self, k: char, upper: bool) {
        let ls = &self.letters;
        // "uo" (không tính u của "qu") thành "ươ".
        let pair = (0..ls.len().saturating_sub(1)).rev().find(|&i| {
            ls[i].base == 'u' && ls[i + 1].base == 'o' && !(i == 1 && ls[0].base == 'q')
        });
        if let Some(i) = pair {
            if ls[i].mark == Mark::Horn && ls[i + 1].mark == Mark::Horn {
                self.letters[i].mark = Mark::None;
                self.letters[i + 1].mark = Mark::None;
                self.undo(k, upper);
            } else {
                self.letters[i].mark = Mark::Horn;
                self.letters[i + 1].mark = Mark::Horn;
            }
            return;
        }
        let telex = self.cfg.method == InputMethod::Telex;
        let target = ls
            .iter()
            .rposition(|l| matches!(l.base, 'o' | 'u') || (telex && l.base == 'a'));
        match target {
            Some(i) => {
                let mark = if ls[i].base == 'a' {
                    Mark::Breve
                } else {
                    Mark::Horn
                };
                self.set_mark(Some(i), mark, k, upper);
            }
            // Telex: "w" đứng riêng thành "ư".
            None if telex => self.letters.push(Letter {
                base: 'u',
                mark: Mark::Horn,
                upper,
            }),
            None => self.push(k, upper),
        }
    }

    fn set_mark(&mut self, target: Option<usize>, mark: Mark, k: char, upper: bool) {
        match target {
            None => self.push(k, upper),
            Some(i) if self.letters[i].mark == mark => {
                self.letters[i].mark = Mark::None;
                self.undo(k, upper);
            }
            Some(i) => self.letters[i].mark = mark,
        }
    }

    /// Gõ lặp để hủy: thêm phím đó như chữ thường và gõ nguyên văn phần còn lại của từ.
    fn undo(&mut self, k: char, upper: bool) {
        self.push(k, upper);
        self.locked = true;
    }

    fn push(&mut self, base: char, upper: bool) {
        self.letters.push(Letter {
            base,
            mark: Mark::None,
            upper,
        });
    }

    fn has_vowel(&self) -> bool {
        self.letters.iter().any(|l| is_vowel(l.base))
    }

    /// Dãy phím (theo kiểu gõ hiện tại) cho ra đúng trạng thái hiện tại.
    fn canonical_raw(&self) -> String {
        let vni = self.cfg.method == InputMethod::Vni;
        let mut s = String::new();
        for l in &self.letters {
            s.push(if l.upper {
                l.base.to_ascii_uppercase()
            } else {
                l.base
            });
            let key = match (l.mark, vni) {
                (Mark::None, _) => None,
                (Mark::Hat, true) => Some('6'),
                (Mark::Horn, true) => Some('7'),
                (Mark::Breve, true) => Some('8'),
                (Mark::Bar, true) => Some('9'),
                (Mark::Hat, false) => Some(l.base),
                (Mark::Horn | Mark::Breve, false) => Some('w'),
                (Mark::Bar, false) => Some('d'),
            };
            s.extend(key);
        }
        let tone_key = match (self.tone, vni) {
            (Tone::None, _) => None,
            (Tone::Sac, true) => Some('1'),
            (Tone::Huyen, true) => Some('2'),
            (Tone::Hoi, true) => Some('3'),
            (Tone::Nga, true) => Some('4'),
            (Tone::Nang, true) => Some('5'),
            (Tone::Sac, false) => Some('s'),
            (Tone::Huyen, false) => Some('f'),
            (Tone::Hoi, false) => Some('r'),
            (Tone::Nga, false) => Some('x'),
            (Tone::Nang, false) => Some('j'),
        };
        s.extend(tone_key);
        s
    }
}
