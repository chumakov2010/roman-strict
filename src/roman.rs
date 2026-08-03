use std::fmt;

pub const MIN_VALUE: u32 = 1;
pub const MAX_VALUE: u32 = 3999;

const NUMERALS: [(u32, &str); 13] = [
    (1000, "M"),
    (900, "CM"),
    (500, "D"),
    (400, "CD"),
    (100, "C"),
    (90, "XC"),
    (50, "L"),
    (40, "XL"),
    (10, "X"),
    (9, "IX"),
    (5, "V"),
    (4, "IV"),
    (1, "I"),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RomanError {
    Empty,
    InvalidCharacter(char),
    InvalidSubtractive,
    OutOfRange(u32),
    NonCanonical,
}

impl fmt::Display for RomanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RomanError::Empty => write!(f, "empty numeral"),
            RomanError::InvalidCharacter(c) => write!(f, "invalid Roman character: {c}"),
            RomanError::InvalidSubtractive => write!(f, "invalid subtractive pair"),
            RomanError::OutOfRange(n) => write!(f, "value outside 1..=3999: {n}"),
            RomanError::NonCanonical => write!(f, "numeral is not in canonical form"),
        }
    }
}

impl std::error::Error for RomanError {}

pub fn parse(input: &str) -> Result<u32, RomanError> {
    if input.is_empty() {
        return Err(RomanError::Empty);
    }

    let chars: Vec<char> = input.chars().collect();
    let mut total: i32 = 0;

    for index in 0..chars.len() {
        let value = value_of(chars[index]).ok_or(RomanError::InvalidCharacter(chars[index]))?;

        if let Some(next_char) = chars.get(index + 1) {
            let next_value = value_of(*next_char).ok_or(RomanError::InvalidCharacter(*next_char))?;
            if value < next_value {
                if !is_subtractive(chars[index], *next_char) {
                    return Err(RomanError::InvalidSubtractive);
                }
                total -= value;
                continue;
            }
        }

        total += value;
    }

    if total < MIN_VALUE as i32 || total > MAX_VALUE as i32 {
        return Err(RomanError::OutOfRange(total.max(0) as u32));
    }

    let value = total as u32;
    if to_roman(value)? != input {
        return Err(RomanError::NonCanonical);
    }

    Ok(value)
}

pub fn to_roman(mut value: u32) -> Result<String, RomanError> {
    if !(MIN_VALUE..=MAX_VALUE).contains(&value) {
        return Err(RomanError::OutOfRange(value));
    }

    let mut out = String::new();
    for (amount, symbol) in NUMERALS {
        while value >= amount {
            out.push_str(symbol);
            value -= amount;
        }
    }
    Ok(out)
}

fn value_of(ch: char) -> Option<i32> {
    match ch {
        'I' => Some(1),
        'V' => Some(5),
        'X' => Some(10),
        'L' => Some(50),
        'C' => Some(100),
        'D' => Some(500),
        'M' => Some(1000),
        _ => None,
    }
}

fn is_subtractive(left: char, right: char) -> bool {
    matches!(
        (left, right),
        ('I', 'V') | ('I', 'X') | ('X', 'L') | ('X', 'C') | ('C', 'D') | ('C', 'M')
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_additive_forms() {
        assert_eq!(parse("III").unwrap(), 3);
        assert_eq!(parse("MMMDCCCLXXXVIII").unwrap(), 3888);
    }

    #[test]
    fn parses_subtractive_forms() {
        assert_eq!(parse("IV").unwrap(), 4);
        assert_eq!(parse("MCMXCIV").unwrap(), 1994);
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(parse(""), Err(RomanError::Empty));
    }

    #[test]
    fn rejects_unknown_characters() {
        assert_eq!(parse("MCMA"), Err(RomanError::InvalidCharacter('A')));
    }

    #[test]
    fn rejects_bad_subtractive_pairs() {
        assert_eq!(parse("VX"), Err(RomanError::InvalidSubtractive));
        assert_eq!(parse("IC"), Err(RomanError::InvalidSubtractive));
    }

    #[test]
    fn rejects_non_canonical_repetition() {
        assert_eq!(parse("IIII"), Err(RomanError::NonCanonical));
        assert_eq!(parse("VIIII"), Err(RomanError::NonCanonical));
    }

    #[test]
    fn rejects_out_of_range_values() {
        assert_eq!(parse("MMMM"), Err(RomanError::OutOfRange(4000)));
        assert_eq!(to_roman(0), Err(RomanError::OutOfRange(0)));
    }

    #[test]
    fn round_trips_all_supported_values() {
        for value in MIN_VALUE..=MAX_VALUE {
            let numeral = to_roman(value).unwrap();
            assert_eq!(parse(&numeral), Ok(value));
        }
    }
}
