//! What the views of the Yii starter take from PHP itself, where `blackcube-php-compat` has no function for it yet.

use percent_encoding::{AsciiSet, NON_ALPHANUMERIC, utf8_percent_encode};
use serde_json::Value;

/// What `urlencode()` leaves as it is, the space aside: letters, digits, `-`, `_` and `.`.
const URL_ENCODED: &AsciiSet = &NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.');

/// Whether PHP takes a value as not empty: `''`, `'0'`, `0`, `false`, `null` and `[]` are empty.
pub fn is_truthy(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => false,
        Some(Value::Bool(boolean)) => *boolean,
        Some(Value::Number(number)) => number.as_f64() != Some(0.0),
        Some(Value::String(text)) => is_filled(text),
        Some(Value::Array(list)) => list.is_empty() == false,
        Some(Value::Object(object)) => object.is_empty() == false,
    }
}

/// Whether PHP takes a text as not empty.
pub fn is_filled(text: &str) -> bool {
    text.is_empty() == false && text != "0"
}

/// `trim()`
pub fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// `json_encode()` with its default flags: a slash is written `\/`, a character out of ASCII `\uXXXX`.
pub fn json_encode(value: &Value) -> String {
    let mut encoded = String::new();

    for character in value.to_string().chars() {
        match character {
            '/' => encoded.push_str("\\/"),
            character if character.is_ascii() => encoded.push(character),
            character => {
                for unit in character.encode_utf16(&mut [0; 2]) {
                    encoded.push_str(&format!("\\u{unit:04x}"));
                }
            }
        }
    }

    encoded
}

/// `urlencode()`: a space is written `+`, everything but letters, digits, `-`, `_` and `.` is written `%XX`.
pub fn urlencode(value: &str) -> String {
    utf8_percent_encode(value, URL_ENCODED).to_string().replace("%20", "+")
}
