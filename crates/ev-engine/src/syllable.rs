//! Phân tích âm tiết: phụ âm đầu + vần (nguyên âm, âm cuối), kiểm tra chính tả và chọn chỗ đặt dấu thanh.

use crate::chars::{compose, is_vowel, Mark, Tone};

/// Một chữ cái trong từ đang gõ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    /// Chữ gốc viết thường (a-z), hoặc ký tự khác (chữ số) giữ nguyên.
    pub base: char,
    pub mark: Mark,
    pub upper: bool,
}

/// Kiểu đặt dấu cho các vần `oa`, `oe`, `uy` không có âm cuối.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToneStyle {
    /// hoà, hoè, thuỷ
    #[default]
    New,
    /// hòa, hòe, thủy
    Old,
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh", "nh",
    "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// Vần hợp lệ (đã có dấu phụ, chưa có thanh): (vần, được đứng không âm cuối, được có âm cuối).
const NUCLEI: &[(&str, bool, bool)] = &[
    ("a", true, true),
    ("ă", false, true),
    ("â", false, true),
    ("e", true, true),
    ("ê", true, true),
    ("i", true, true),
    ("o", true, true),
    ("ô", true, true),
    ("ơ", true, true),
    ("u", true, true),
    ("ư", true, true),
    ("y", true, true),
    ("ai", true, false),
    ("ao", true, false),
    ("au", true, false),
    ("ay", true, false),
    ("âu", true, false),
    ("ây", true, false),
    ("eo", true, false),
    ("êu", true, false),
    ("ia", true, false),
    ("iê", false, true),
    ("iu", true, false),
    ("oa", true, true),
    ("oă", false, true),
    ("oe", true, true),
    ("oi", true, false),
    ("ôi", true, false),
    ("ơi", true, false),
    ("oo", false, true),
    ("ua", true, false),
    ("uâ", false, true),
    ("uê", true, true),
    ("ui", true, false),
    ("uô", false, true),
    ("uơ", true, false),
    ("uy", true, true),
    ("ưa", true, false),
    ("ưi", true, false),
    ("ươ", false, true),
    ("ưu", true, false),
    ("yê", false, true),
    ("iêu", true, false),
    ("oai", true, false),
    ("oay", true, false),
    ("oeo", true, false),
    ("uây", true, false),
    ("uôi", true, false),
    ("uya", true, false),
    ("uyê", false, true),
    ("uyu", true, false),
    ("ươi", true, false),
    ("ươu", true, false),
    ("yêu", true, false),
];

/// Kết quả phân tích một từ.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parsed {
    /// Vị trí nguyên âm đầu tiên của vần.
    pub vowel_start: usize,
    /// Vị trí ngay sau nguyên âm cuối của vần.
    pub vowel_end: usize,
    pub has_final: bool,
    /// Có thể là tiền tố của một âm tiết đúng (dùng khi đang gõ, dấu phụ còn có thể gõ sau).
    pub prefix_ok: bool,
    /// Là một âm tiết tiếng Việt đúng hoàn chỉnh (dùng khi kết thúc từ).
    pub complete_ok: bool,
    /// Like `prefix_ok`, but the vowels must already carry the right marks (used to pick where a
    /// mark goes).
    pub marks_ok: bool,
}

fn strip(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'ă' | 'â' => 'a',
            'ê' => 'e',
            'ô' | 'ơ' => 'o',
            'ư' => 'u',
            other => other,
        })
        .collect()
}

pub fn parse(letters: &[Letter], tone: Tone) -> Parsed {
    let bases: Vec<char> = letters.iter().map(|l| l.base).collect();
    let all_letters = bases.iter().all(|c| c.is_ascii_lowercase());
    let n = bases.len();

    // Phụ âm đầu: chạy tới nguyên âm đầu tiên, riêng "qu" và "gi" + nguyên âm thì u/i thuộc phụ âm đầu.
    let starts_with =
        |a: char, b: char| n > 2 && bases[0] == a && bases[1] == b && is_vowel(bases[2]);
    let cons_end = if starts_with('q', 'u') || starts_with('g', 'i') {
        2
    } else {
        bases.iter().position(|&c| is_vowel(c)).unwrap_or(n)
    };
    let vowel_end = cons_end
        + bases[cons_end..]
            .iter()
            .take_while(|&&c| is_vowel(c))
            .count();
    let has_final = vowel_end < n;

    let mut out = Parsed {
        vowel_start: cons_end,
        vowel_end,
        has_final,
        prefix_ok: false,
        complete_ok: false,
        marks_ok: false,
    };
    if !all_letters {
        return out;
    }

    let initial: String = bases[..cons_end].iter().collect();
    let fin: String = bases[vowel_end..].iter().collect();
    let initial_exact = INITIALS.contains(&initial.as_str());
    let initial_prefix = INITIALS.iter().any(|i| i.starts_with(initial.as_str()));
    let final_ok = FINALS.contains(&fin.as_str());

    if cons_end == vowel_end {
        // Chưa có nguyên âm: chỉ đúng nếu đang gõ dở phụ âm đầu.
        out.prefix_ok = !has_final && initial_prefix;
        return out;
    }
    if !final_ok {
        return out;
    }

    let nucleus: String = letters[cons_end..vowel_end]
        .iter()
        .map(|l| compose(l.base, l.mark, Tone::None, false))
        .collect();
    let bare = strip(&nucleus);

    let exact = NUCLEI
        .iter()
        .find(|(v, _, _)| *v == nucleus)
        .is_some_and(|&(_, open, closed)| if has_final { closed } else { open });
    let loose = NUCLEI
        .iter()
        .any(|&(v, _, closed)| strip(v) == bare && (!has_final || closed));

    let stop_final = matches!(fin.as_str(), "c" | "ch" | "p" | "t");
    let tone_ok = !stop_final || matches!(tone, Tone::None | Tone::Sac | Tone::Nang);

    let marked = NUCLEI
        .iter()
        .any(|&(v, _, closed)| v == nucleus && (!has_final || closed));
    out.prefix_ok = initial_prefix && loose;
    out.marks_ok = initial_prefix && marked;
    out.complete_ok = initial_exact && exact && tone_ok;
    out
}

/// Chỉ số chữ cái nhận dấu thanh, hoặc `None` nếu từ chưa có nguyên âm.
pub fn tone_position(letters: &[Letter], p: &Parsed, style: ToneStyle) -> Option<usize> {
    let (s, e) = (p.vowel_start, p.vowel_end);
    if s >= e {
        return None;
    }
    // Có chữ mang dấu phụ (â ê ô ơ ư ă) thì dấu thanh đặt vào chữ đó; "ươ" lấy chữ sau (ơ).
    if let Some(last) = (s..e).rev().find(|&i| letters[i].mark != Mark::None) {
        return Some(last);
    }
    let len = e - s;
    if len == 1 {
        return Some(s);
    }
    if p.has_final {
        return Some(e - 1);
    }
    if len == 2 {
        let pair = (letters[s].base, letters[s + 1].base);
        let second = matches!(pair, ('o', 'a') | ('o', 'e') | ('u', 'y'));
        return Some(if second && style == ToneStyle::New {
            s + 1
        } else {
            s
        });
    }
    Some(s + 1)
}
