//! Values of the manifest as HTML. Each text goes through `safe`, and what is missing reads "not measured".

use serde_json::Value;

/// A text that cannot be read as HTML.
pub fn safe(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;");
    let text = text.replace('>', "&gt;").replace('"', "&quot;");
    text.replace('\'', "&#39;")
}

/// A value of the manifest.
pub fn show(value: &Value) -> String {
    match value {
        Value::Null => "not measured".into(),
        Value::String(text) => safe(text),
        other => safe(&other.to_string()),
    }
}

/// The word of a check with its colour. Only `PASS` and `green` are green.
pub fn mark(value: &Value) -> String {
    let word = show(value);
    let class = match word.as_str() {
        "PASS" | "green" => "green",
        "not measured" => "grey",
        _ => "red",
    };
    format!("<b class=\"{class}\">{word}</b>")
}

/// A sentence of a lesson. The words between two `backticks` become code.
pub fn prose(text: &str) -> String {
    let parts = text.split('`').enumerate();
    let part = |(n, part): (usize, &str)| match n % 2 {
        0 => safe(part),
        _ => format!("<code>{}</code>", safe(part)),
    };
    parts.map(part).collect()
}

/// The pattern with the values of `from` in the place of their names: `{passed} passed`. Nothing when `from` is missing.
pub fn fill(from: &Value, pattern: &str) -> String {
    let Some(values) = from.as_object() else {
        return String::new();
    };
    let mut text = String::new();
    for (n, part) in pattern.split(['{', '}']).enumerate() {
        text += &match n % 2 {
            0 => part.to_string(),
            _ => show(values.get(part).unwrap_or(&Value::Null)),
        };
    }
    text
}

/// The entries of a list. A missing list has none.
pub fn rows(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// Each item, already HTML, as a point of a list.
pub fn list(items: impl Iterator<Item = String>) -> String {
    let items: String = items.map(|item| format!("<li>{item}</li>")).collect();
    format!("<ul>{items}</ul>")
}
