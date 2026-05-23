use std::{fs, path::Path};

use serde::Serialize;

use crate::parser::stacktrace::StackFrame;

#[derive(Debug, Clone, Serialize)]
pub struct FileContext {
    pub file: String,
    pub absolute_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub target_line: Option<usize>,
    pub snippet: String,
}

pub fn resolve_context(root: &Path, frames: &[StackFrame], radius: usize) -> Vec<FileContext> {
    frames
        .iter()
        .filter_map(|frame| read_frame_context(root, frame, radius))
        .collect()
}

fn read_frame_context(root: &Path, frame: &StackFrame, radius: usize) -> Option<FileContext> {
    let path = root.join(&frame.file);
    let content = fs::read_to_string(&path).ok()?;
    let lines: Vec<_> = content.lines().collect();
    if lines.is_empty() {
        return None;
    }

    let target = frame.line.unwrap_or(1).saturating_sub(1);
    let start = target.saturating_sub(radius);
    let end = usize::min(lines.len(), target + radius + 1);
    let snippet = lines[start..end]
        .iter()
        .enumerate()
        .map(|(idx, line)| {
            let line_number = start + idx + 1;
            let marker = if Some(line_number) == frame.line {
                ">"
            } else {
                " "
            };
            format!("{} {:>5} | {}", marker, line_number, line)
        })
        .collect::<Vec<_>>()
        .join("\n");

    Some(FileContext {
        file: frame.file.clone(),
        absolute_path: path.canonicalize().unwrap_or(path).display().to_string(),
        start_line: start + 1,
        end_line: end,
        target_line: frame.line,
        snippet,
    })
}
