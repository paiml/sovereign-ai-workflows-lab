//! The result of one check: the numbers for the page, and the reasons why it is not green.

use serde_json::Value;

#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub detail: Value,
    pub failed: Vec<String>,
    pub unknown: Vec<String>,
}

impl Found {
    /// The check gave no answer that this tool can read, and `why`.
    pub fn unknown(why: String) -> Found {
        Found {
            detail: Value::Null,
            failed: vec![],
            unknown: vec![why],
        }
    }

    /// The check gave an answer. It is green when `failed` is empty.
    pub fn from(detail: Value, failed: Vec<String>) -> Found {
        Found {
            detail,
            failed,
            unknown: vec![],
        }
    }

    /// The one word for the page. What is not known comes first, also when something else failed.
    pub fn word(&self) -> &'static str {
        match (self.unknown.is_empty(), self.failed.is_empty()) {
            (false, _) => "not measured",
            (true, false) => "FAIL",
            (true, true) => "PASS",
        }
    }
}
