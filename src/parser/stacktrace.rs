use regex::Regex;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ParsedError {
    pub headline: String,
    pub error_type: Option<String>,
    pub frames: Vec<StackFrame>,
    pub raw_excerpt: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StackFrame {
    pub file: String,
    pub line: Option<usize>,
    pub column: Option<usize>,
    pub symbol: Option<String>,
}

pub fn parse_error(input: &str) -> Option<ParsedError> {
    let headline = input
        .lines()
        .find(|line| looks_like_error(line))
        .or_else(|| input.lines().find(|line| !line.trim().is_empty()))?
        .trim()
        .to_string();

    let error_type = extract_error_type(&headline);
    let frames = extract_frames(input);
    let raw_excerpt = input
        .lines()
        .rev()
        .take(80)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect::<Vec<_>>()
        .join("\n");

    Some(ParsedError {
        headline,
        error_type,
        frames,
        raw_excerpt,
    })
}

fn looks_like_error(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains("error")
        || lower.contains("exception")
        || lower.contains("panic")
        || lower.contains("failed")
        || lower.contains("traceback")
}

fn extract_error_type(headline: &str) -> Option<String> {
    let re = Regex::new(r"(?P<kind>[A-Za-z_][A-Za-z0-9_.]*(Error|Exception|Panic))").ok()?;
    re.captures(headline)
        .and_then(|captures| captures.name("kind"))
        .map(|kind| kind.as_str().to_string())
}

fn extract_frames(input: &str) -> Vec<StackFrame> {
    let patterns = [
        r"(?P<file>[./A-Za-z0-9_\-]+(?:\.[A-Za-z0-9_]+)):(?P<line>\d+):(?P<column>\d+)",
        r#"File "(?P<file>[^"]+)", line (?P<line>\d+)"#,
        r"at (?P<symbol>[A-Za-z0-9_.$<>]+)? ?\((?P<file>[^:)]+):(?P<line>\d+):(?P<column>\d+)\)",
        r"--> (?P<file>[^:]+):(?P<line>\d+):(?P<column>\d+)",
    ];

    let mut frames = Vec::new();
    for pattern in patterns {
        if let Ok(re) = Regex::new(pattern) {
            for captures in re.captures_iter(input) {
                let file = captures
                    .name("file")
                    .map(|m| m.as_str().trim().to_string())
                    .unwrap_or_default();
                if file.is_empty() {
                    continue;
                }
                let symbol = captures.name("symbol").map(|m| m.as_str().to_string());
                frames.push(StackFrame {
                    file,
                    line: captures
                        .name("line")
                        .and_then(|m| m.as_str().parse::<usize>().ok()),
                    column: captures
                        .name("column")
                        .and_then(|m| m.as_str().parse::<usize>().ok()),
                    symbol,
                });
            }
        }
    }

    frames.sort_by(|a, b| a.file.cmp(&b.file).then(a.line.cmp(&b.line)));
    frames.dedup_by(|a, b| a.file == b.file && a.line == b.line && a.column == b.column);
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rust_style_frame() {
        let parsed = parse_error("error[E0425]: cannot find value\n --> src/main.rs:10:5").unwrap();
        assert_eq!(parsed.frames[0].file, "src/main.rs");
        assert_eq!(parsed.frames[0].line, Some(10));
    }
}
