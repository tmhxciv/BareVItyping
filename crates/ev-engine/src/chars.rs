//! Bảng ký tự: ghép chữ gốc + dấu phụ (mũ, móc, trăng, gạch) + thanh điệu thành ký tự Unicode dựng sẵn.

/// Dấu phụ gắn trên một chữ cái.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Mark {
    #[default]
    None,
    /// Mũ: â ê ô
    Hat,
    /// Móc: ơ ư
    Horn,
    /// Trăng: ă
    Breve,
    /// Gạch ngang: đ
    Bar,
}

/// Thanh điệu của cả âm tiết.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    None,
    Sac,
    Huyen,
    Hoi,
    Nga,
    Nang,
}

impl Tone {
    fn index(self) -> usize {
        match self {
            Tone::None => 0,
            Tone::Sac => 1,
            Tone::Huyen => 2,
            Tone::Hoi => 3,
            Tone::Nga => 4,
            Tone::Nang => 5,
        }
    }
}

/// Mỗi dòng: chữ gốc, dấu phụ, 6 dạng theo thứ tự không dấu, sắc, huyền, hỏi, ngã, nặng.
const VOWELS: &[(char, Mark, [char; 6])] = &[
    ('a', Mark::None, ['a', 'á', 'à', 'ả', 'ã', 'ạ']),
    ('a', Mark::Breve, ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ']),
    ('a', Mark::Hat, ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ']),
    ('e', Mark::None, ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ']),
    ('e', Mark::Hat, ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ']),
    ('i', Mark::None, ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị']),
    ('o', Mark::None, ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ']),
    ('o', Mark::Hat, ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ']),
    ('o', Mark::Horn, ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ']),
    ('u', Mark::None, ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ']),
    ('u', Mark::Horn, ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự']),
    ('y', Mark::None, ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ']),
];

pub fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// Dấu phụ `mark` có đặt được lên chữ gốc `base` không.
pub fn accepts(base: char, mark: Mark) -> bool {
    match mark {
        Mark::None => true,
        Mark::Bar => base == 'd',
        _ => VOWELS.iter().any(|(b, m, _)| *b == base && *m == mark),
    }
}

/// Ghép một chữ cái. Chữ không có trong bảng (phụ âm, chữ số) giữ nguyên.
pub fn compose(base: char, mark: Mark, tone: Tone, upper: bool) -> char {
    let c = if base == 'd' && mark == Mark::Bar {
        'đ'
    } else {
        VOWELS
            .iter()
            .find(|(b, m, _)| *b == base && *m == mark)
            .map(|(_, _, forms)| forms[tone.index()])
            .unwrap_or(base)
    };
    if upper {
        c.to_uppercase().next().unwrap_or(c)
    } else {
        c
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compose_basic() {
        assert_eq!(compose('a', Mark::Hat, Tone::Nga, false), 'ẫ');
        assert_eq!(compose('u', Mark::Horn, Tone::Huyen, true), 'Ừ');
        assert_eq!(compose('d', Mark::Bar, Tone::None, true), 'Đ');
        assert_eq!(compose('n', Mark::None, Tone::Sac, false), 'n');
    }
}
