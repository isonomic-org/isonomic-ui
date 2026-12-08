// Copyright 2026 Anud Inc.
// SPDX-License-Identifier: GPL-3.0-or-later

//! Values as the case files carry them, and exact comparison.
//!
//! Values JSON cannot carry are tagged objects: `{"$num": "NaN"}`,
//! `{"$num": "-0"}`, `{"$num": "Infinity"}`, `{"$int": "…"}`,
//! `{"$undef": true}`, `{"$utf16": [...]}` for a string with a lone
//! surrogate, `{"$date": "…"}` and `{"$bytes": "…"}`.

use serde_json::Value;

/// A string from a case, with its UTF-16 code units as recorded and the text
/// the library is given: the same, or with each lone surrogate replaced by
/// U+FFFD.
#[derive(Clone, Debug)]
pub struct Text {
    pub units: Vec<u16>,
    pub text: String,
}

impl Text {
    /// Decodes a plain or `$utf16`-tagged string.
    pub fn decode(value: &Value) -> Option<Self> {
        let units: Vec<u16> = match value {
            Value::String(text) => text.encode_utf16().collect(),
            Value::Object(map) => map
                .get("$utf16")?
                .as_array()?
                .iter()
                .map(|unit| unit.as_u64().and_then(|unit| u16::try_from(unit).ok()))
                .collect::<Option<_>>()?,
            _ => return None,
        };
        let text = String::from_utf16_lossy(&units);
        Some(Self { units, text })
    }

    /// The units of each scalar of `text`, in order, with its byte offset:
    /// `(utf16_start, utf16_len, utf8_start)`.
    fn scalars(&self) -> Vec<(usize, usize, usize)> {
        let mut out = Vec::new();
        let mut unit = 0;
        let mut byte = 0;
        for decoded in char::decode_utf16(self.units.iter().copied()) {
            let (len, width) = match decoded {
                Ok(ch) => (ch.len_utf16(), ch.len_utf8()),
                // A lone surrogate becomes U+FFFD, three bytes.
                Err(_) => (1, '\u{FFFD}'.len_utf8()),
            };
            out.push((unit, len, byte));
            unit += len;
            byte += width;
        }
        out
    }

    /// The byte offset in `text` of UTF-16 offset `unit`, or `None` when
    /// `unit` falls inside a surrogate pair or past the end.
    pub fn utf8_offset(&self, unit: usize) -> Option<usize> {
        if unit == self.units.len() {
            return Some(self.text.len());
        }
        self.scalars()
            .into_iter()
            .find(|(start, _, _)| *start == unit)
            .map(|(_, _, byte)| byte)
    }

    /// The UTF-16 offset of byte offset `byte` in `text`, or `None` when
    /// `byte` is not on a character boundary.
    pub fn utf16_offset(&self, byte: usize) -> Option<usize> {
        if byte == self.text.len() {
            return Some(self.units.len());
        }
        self.scalars()
            .into_iter()
            .find(|(_, _, start)| *start == byte)
            .map(|(unit, _, _)| unit)
    }

    /// Every UTF-16 unit of the scalar that starts at byte `byte`: what a
    /// match of that character covers in the recorded unit.
    pub fn utf16_units_at(&self, byte: usize) -> Option<std::ops::Range<usize>> {
        self.scalars()
            .into_iter()
            .find(|(_, _, start)| *start == byte)
            .map(|(unit, len, _)| unit..unit + len)
    }
}

/// A number from a case: an integer, a float, or a tagged float.
#[derive(Debug)]
enum Number {
    Int(i128),
    Float(f64),
}

fn number(value: &Value) -> Option<Number> {
    match value {
        Value::Number(n) => n
            .as_i64()
            .map(|n| Number::Int(n.into()))
            .or_else(|| n.as_u64().map(|n| Number::Int(n.into())))
            .or_else(|| n.as_f64().map(Number::Float)),
        Value::Object(map) if map.len() == 1 => {
            if let Some(Value::String(tag)) = map.get("$num") {
                return Some(Number::Float(match tag.as_str() {
                    "NaN" => f64::NAN,
                    "-0" => -0.0,
                    "Infinity" => f64::INFINITY,
                    "-Infinity" => f64::NEG_INFINITY,
                    other => other.parse().ok()?,
                }));
            }
            if let Some(Value::String(digits)) = map.get("$int") {
                return digits.parse().ok().map(Number::Int);
            }
            None
        }
        _ => None,
    }
}

/// Whether two decoded values are the same: exact, with floats compared by
/// their bits (so `-0` differs from `0` and `NaN` equals the same `NaN`) and
/// strings by their UTF-16 units.
pub fn same(a: &Value, b: &Value) -> bool {
    if let (Some(x), Some(y)) = (number(a), number(b)) {
        return match (x, y) {
            (Number::Int(x), Number::Int(y)) => x == y,
            (Number::Float(x), Number::Float(y)) => x.to_bits() == y.to_bits(),
            (Number::Int(i), Number::Float(f)) | (Number::Float(f), Number::Int(i)) => {
                f.fract() == 0.0 && !(f == 0.0 && f.is_sign_negative()) && f as i128 == i
            }
        };
    }
    if let (Some(x), Some(y)) = (Text::decode(a), Text::decode(b)) {
        return x.units == y.units;
    }
    match (a, b) {
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(x, y)| same(x, y))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(key, value)| y.get(key).is_some_and(|other| same(value, other)))
        }
        _ => a == b,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn offsets_convert_between_utf16_and_utf8() {
        let text = Text::decode(&json!("a👍é")).unwrap();
        assert_eq!(text.utf8_offset(0), Some(0));
        assert_eq!(text.utf8_offset(1), Some(1));
        // Inside the pair.
        assert_eq!(text.utf8_offset(2), None);
        assert_eq!(text.utf8_offset(3), Some(5));
        assert_eq!(text.utf8_offset(4), Some(7));
        assert_eq!(text.utf16_offset(5), Some(3));
        assert_eq!(text.utf16_offset(6), None);
        assert_eq!(text.utf16_units_at(1), Some(1..3));
    }

    #[test]
    fn a_lone_surrogate_becomes_a_replacement_character() {
        let text = Text::decode(&json!({"$utf16": [97, 0xD800, 98]})).unwrap();
        assert_eq!(text.text, "a\u{FFFD}b");
        assert_eq!(text.utf8_offset(2), Some(4));
        assert_eq!(text.utf16_offset(4), Some(2));
    }

    #[test]
    fn numbers_compare_by_bits() {
        assert!(same(&json!({"$num": "NaN"}), &json!({"$num": "NaN"})));
        assert!(!same(&json!({"$num": "-0"}), &json!(0)));
        assert!(same(&json!(3), &json!(3.0)));
        assert!(same(
            &json!({"$int": "9007199254740993"}),
            &json!(9007199254740993u64)
        ));
        assert!(!same(&json!([1, 2]), &json!([2, 1])));
        assert!(same(&json!({"$utf16": [97]}), &json!("a")));
    }
}
