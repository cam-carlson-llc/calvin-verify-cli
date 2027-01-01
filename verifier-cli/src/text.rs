// verifier-cli/src/text.rs
//
// Files, folders and records are named by other people. Their text is cleaned before it is
// shown, so it can't add lines to a report, reorder them or send commands to the terminal.

use std::fmt::Display;

use serde_json::Value;
use verifier_core::VerificationResult;

/// Replaces everything that could move text out of its place on the line.
pub fn clean(text: &str) -> String
{
    text.chars()
        .map(|c| if c.is_control() || is_layout_control(c) { char::REPLACEMENT_CHARACTER } else { c })
        .collect()
}

/// Line separators, and marks that change the direction of the text around them.
fn is_layout_control(c: char) -> bool
{
    matches!(c, '\u{2028}' | '\u{2029}' | '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A copy with every text value cleaned, whichever fields the result has.
/// The raw record and assertions are only shown as JSON, so they are left out.
pub fn clean_result(result: &VerificationResult) -> VerificationResult
{
    let shown = VerificationResult { manifest_json: None, assertions: None, ..result.clone() };
    let mut value = serde_json::to_value(shown).expect("a result is valid JSON");
    clean_values(&mut value);
    serde_json::from_value(value).expect("cleaning keeps the result's structure")
}

fn clean_values(value: &mut Value)
{
    match value
    {
        Value::String(text) => *text = clean(text),
        Value::Array(items) => items.iter_mut().for_each(clean_values),
        Value::Object(fields) => fields.values_mut().for_each(clean_values),
        _ => {}
    }
}

pub fn print_error(message: impl Display)
{
    eprintln!("Error: {}", clean(&message.to_string()));
}

pub fn print_warning(message: impl Display)
{
    eprintln!("Warning: {}", clean(&message.to_string()));
}

#[cfg(test)]
mod tests
{
    use super::clean;

    #[test]
    fn replaces_text_that_could_change_the_layout()
    {
        assert_eq!(clean("a\u{1b}[2Jb\nc\r"), "a\u{fffd}[2Jb\u{fffd}c\u{fffd}");
        assert_eq!(clean("photo\u{202e}gpj.exe"), "photo\u{fffd}gpj.exe");
        assert_eq!(clean("Zoë 写真 👩‍🚀.jpg"), "Zoë 写真 👩‍🚀.jpg");
    }
}
