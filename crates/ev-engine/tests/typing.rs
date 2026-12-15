//! Kiểm thử engine bằng cách giả lập một ô nhập liệu dùng composition (giống TSF).

use ev_engine::{Config, Engine, InputMethod, KeyResult, ToneStyle};
use proptest::prelude::*;

/// Ô nhập liệu giả: phần đã commit + vùng composition.
struct Field {
    engine: Engine,
    text: String,
    composition: String,
}

impl Field {
    fn new(cfg: Config) -> Self {
        Field {
            engine: Engine::new(cfg),
            text: String::new(),
            composition: String::new(),
        }
    }

    /// '<' là Backspace, '~' là Esc, ký tự khác là phím thường.
    fn press(&mut self, ch: char) {
        let result = match ch {
            '<' => self.engine.backspace(),
            '~' => self.engine.escape(),
            c => self.engine.key(c),
        };
        match result {
            KeyResult::Composing(s) => self.composition = s,
            KeyResult::Commit(s) => {
                self.text.push_str(&s);
                self.composition.clear();
                self.text.push(ch);
            }
            KeyResult::Pass => match ch {
                '<' => {
                    self.text.pop();
                }
                '~' => {}
                c => self.text.push(c),
            },
        }
    }

    fn type_all(&mut self, keys: &str) -> String {
        keys.chars().for_each(|c| self.press(c));
        let tail = self.engine.commit();
        self.composition.clear();
        format!("{}{}", self.text, tail)
    }
}

fn run_file(cfg: Config, data: &str) {
    let mut failures = Vec::new();
    for line in data
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
    {
        let (keys, expected) = line.split_once('\t').unwrap_or((line, ""));
        let got = Field::new(cfg).type_all(keys);
        if got != expected {
            failures.push(format!("{keys:?}: mong đợi {expected:?}, nhận {got:?}"));
        }
    }
    assert!(
        failures.is_empty(),
        "{} ca sai:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

const VNI: Config = Config {
    method: InputMethod::Vni,
    tone_style: ToneStyle::New,
    spell_check: true,
};
const TELEX: Config = Config {
    method: InputMethod::Telex,
    tone_style: ToneStyle::New,
    spell_check: true,
};

#[test]
fn vni_cases() {
    run_file(VNI, include_str!("data/vni.txt"));
}

#[test]
fn telex_cases() {
    run_file(TELEX, include_str!("data/telex.txt"));
}

#[test]
fn old_tone_style() {
    let cfg = Config {
        tone_style: ToneStyle::Old,
        ..VNI
    };
    for (keys, expected) in [
        ("hoa2", "hòa"),
        ("thuy3", "thủy"),
        ("hoe2", "hòe"),
        ("hoa2n", "hoàn"),
    ] {
        assert_eq!(Field::new(cfg).type_all(keys), expected);
    }
}

#[test]
fn spell_check_off_keeps_transforms() {
    let cfg = Config {
        spell_check: false,
        ..VNI
    };
    assert_eq!(Field::new(cfg).type_all("ca2c"), "càc");
    let cfg = Config {
        spell_check: false,
        ..TELEX
    };
    assert_eq!(Field::new(cfg).type_all("case"), "cáe");
}

#[test]
fn composition_shows_progress() {
    let mut e = Engine::new(VNI);
    let shown: Vec<String> = "tie6ng1"
        .chars()
        .map(|c| match e.key(c) {
            KeyResult::Composing(s) => s,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(shown, ["t", "ti", "tie", "tiê", "tiên", "tiêng", "tiếng"]);
    assert_eq!(e.key('.'), KeyResult::Commit("tiếng".into()));
    assert!(!e.is_composing());
}

/// A word-final "ươ" is written "uơ" once it has a tone or is committed (thuở); treat the two
/// spellings as equal when comparing display and commit.
fn norm(s: &str) -> String {
    let mut out: Vec<char> = s.chars().collect();
    let n = out.len();
    // Only the last letter: "uơ" inside a word (thuờng) is a real bug, not a spelling choice.
    if n >= 2 && "ơớờởỡợƠỚỜỞỠỢ".contains(out[n - 1]) {
        out[n - 2] = match out[n - 2] {
            'u' => 'ư',
            'U' => 'Ư',
            c => c,
        };
    }
    out.into_iter().collect()
}

fn arb_keys_len(
    alphabet: &'static str,
    len: std::ops::Range<usize>,
) -> impl Strategy<Value = String> {
    let chars: Vec<char> = alphabet.chars().collect();
    proptest::collection::vec(proptest::sample::select(chars), len)
        .prop_map(|v| v.into_iter().collect())
}

fn arb_keys(alphabet: &'static str) -> impl Strategy<Value = String> {
    arb_keys_len(alphabet, 0..24)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4000))]

    /// Không bao giờ panic, với mọi dãy phím, cả Backspace và Esc.
    #[test]
    fn never_panics(keys in arb_keys("aeiouydgnhtcqkmpwsfrxjz0123456789 .<~AEDW"), telex in any::<bool>(), spell in any::<bool>()) {
        let cfg = Config { method: if telex { InputMethod::Telex } else { InputMethod::Vni }, spell_check: spell, ..VNI };
        Field::new(cfg).type_all(&keys);
    }

}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2000, max_global_rejects: 200_000, ..ProptestConfig::default() })]

    /// Đang hiển thị chữ tiếng Việt thì Backspace xóa đúng một ký tự cuối.
    #[test]
    fn backspace_removes_last_char(
        init in proptest::sample::select(vec!["", "t", "ng", "d", "h", "ch", "qu", "gi", "tr", "kh", "b"]),
        vowels in arb_keys_len("aeiouy", 1..4),
        fin in proptest::sample::select(vec!["", "n", "ng", "c", "t", "m", "nh", "ch", "p"]),
        mods in arb_keys_len("123456789sfrxjwdaeo", 0..4),
        split in 0usize..4,
        telex in any::<bool>(),
    ) {
        let cfg = Config { method: if telex { InputMethod::Telex } else { InputMethod::Vni }, ..VNI };
        let at = split.min(mods.len());
        let keys = format!("{init}{vowels}{}{fin}{}", &mods[..at], &mods[at..]);
        let mut e = Engine::new(cfg);
        for c in keys.chars() { if e.is_word_key(c) { e.key(c); } }
        let before = e.display();
        prop_assume!(e.is_composing() && before != e.raw());
        let KeyResult::Composing(after) = e.backspace() else { panic!("backspace phải trả Composing") };
        let mut expected = before.clone();
        expected.pop();
        prop_assert_eq!(norm(&after), norm(&expected), "phím {:?}", keys);
    }

}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(4000))]

    /// Kết quả commit luôn là chữ tiếng Việt đã ghép hoặc đúng các phím đã gõ.
    #[test]
    fn commit_is_composed_or_raw(keys in arb_keys("aeiouydgnhtcmpwsfrxj0123456789"), telex in any::<bool>()) {
        let cfg = Config { method: if telex { InputMethod::Telex } else { InputMethod::Vni }, ..VNI };
        let mut e = Engine::new(cfg);
        for c in keys.chars() { if e.is_word_key(c) { e.key(c); } }
        let raw = e.raw().to_string();
        let shown = e.display();
        let committed = e.commit();
        prop_assert!(committed == raw || norm(&committed) == norm(&shown), "commit {:?}, raw {:?}, shown {:?}", committed, raw, shown);
    }
}
