use std::fmt;

/// Type of record detected from an input line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordType {
    Integer,
    Float,
    Alphabet,
    AlphaNumeric,
}

impl fmt::Display for RecordType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordType::Integer => write!(f, "Integer"),
            RecordType::Float => write!(f, "Float"),
            RecordType::Alphabet => write!(f, "Alphabet"),
            RecordType::AlphaNumeric => write!(f, "AlphaNumeric"),
        }
    }
}

/// Classify a line.
///
/// Examples
///
/// 123        -> Integer
/// 12.45      -> Float
/// Hello      -> Alphabet
/// abc123     -> AlphaNumeric
///
pub fn classify(line: &str) -> RecordType {

    let line = line.trim();

    if line.is_empty() {
        return RecordType::AlphaNumeric;
    }

    // Integer
    if line.chars().all(|c| c.is_ascii_digit()) {
        return RecordType::Integer;
    }

    // Float
    if is_float(line) {
        return RecordType::Float;
    }

    // Alphabet
    if line.chars().all(|c| c.is_ascii_alphabetic()) {
        return RecordType::Alphabet;
    }

    RecordType::AlphaNumeric
}

/// Returns true if the string is a valid float.
fn is_float(s: &str) -> bool {

    let mut dot_count = 0;

    for c in s.chars() {

        if c == '.' {
            dot_count += 1;

            if dot_count > 1 {
                return false;
            }
        } else if !c.is_ascii_digit() {
            return false;
        }
    }

    dot_count == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_examples() {
        assert_eq!(classify("123"), RecordType::Integer);
        assert_eq!(classify("12.45"), RecordType::Float);
        assert_eq!(classify("Hello"), RecordType::Alphabet);
        assert_eq!(classify("abc123"), RecordType::AlphaNumeric);
    }

    #[test]
    fn classifies_trimmed_lines() {
        assert_eq!(classify("  42  "), RecordType::Integer);
        assert_eq!(classify(" 3.14 "), RecordType::Float);
    }
}