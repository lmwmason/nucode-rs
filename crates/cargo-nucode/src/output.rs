//! Structured errors and JSON helpers.

#[derive(Debug)]
pub struct CliError {
    /// Stable machine-readable identifier.
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
}

pub type Result<T> = std::result::Result<T, CliError>;

impl CliError {
    pub fn new(code: &'static str, message: String) -> Self {
        Self {
            code,
            message,
            hint: None,
        }
    }

    pub fn hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn report(&self, json: bool) {
        if json {
            let hint = self
                .hint
                .as_deref()
                .map(|h| format!("\"{}\"", esc(h)))
                .unwrap_or_else(|| "null".into());
            println!(
                "{{\"error\":{{\"code\":\"{}\",\"message\":\"{}\",\"hint\":{hint}}}}}",
                self.code,
                esc(&self.message)
            );
        } else {
            eprintln!("error[{}]: {}", self.code, self.message);
            if let Some(h) = &self.hint {
                eprintln!("hint: {h}");
            }
        }
    }
}

pub fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_json_control_characters() {
        assert_eq!(esc("a\"b\\c\nd\u{1}"), "a\\\"b\\\\c\\nd\\u0001");
    }

    #[test]
    fn hint_is_optional() {
        let e = CliError::new("x", "m".into());
        assert!(e.hint.is_none());
        assert_eq!(e.hint("h").hint.as_deref(), Some("h"));
    }
}
