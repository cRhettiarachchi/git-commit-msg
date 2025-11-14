use std::io::{self, Read};
use std::path::Path;
use std::fs;
use anyhow::{Context, Result};

/// Read input from stdin
pub fn read_from_stdin() -> Result<String> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .context("Failed to read from stdin")?;
    Ok(buffer)
}

/// Read input from a file
pub fn read_from_file(path: &Path) -> Result<String> {
    fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))
}

/// Check if stdin has data (is piped)
pub fn is_stdin_piped() -> bool {
    use std::io::IsTerminal;
    !io::stdin().is_terminal()
}

/// Truncate diff if it exceeds max length
pub fn truncate_diff(diff: &str, max_chars: usize) -> String {
    if diff.len() <= max_chars {
        return diff.to_string();
    }

    let truncated = &diff[..max_chars];
    format!(
        "{}\n\n... (truncated {} characters)",
        truncated,
        diff.len() - max_chars
    )
}

/// Print a boxed message
pub fn print_box(title: &str, content: &str, color: colored::Color) {
    use colored::Colorize;

    let width = 72;
    let border = "─".repeat(width);

    println!("{}", format!("┌{}┐", border).color(color));
    println!("{}", format!("│ {:<width$} │", title, width = width - 2).color(color).bold());
    println!("{}", format!("├{}┤", border).color(color));

    for line in content.lines() {
        // Wrap long lines
        if line.len() > width - 4 {
            for chunk in line.as_bytes().chunks(width - 4) {
                let chunk_str = String::from_utf8_lossy(chunk);
                println!("│ {:<width$} │", chunk_str, width = width - 2);
            }
        } else {
            println!("│ {:<width$} │", line, width = width - 2);
        }
    }

    println!("{}", format!("└{}┘", border).color(color));
}

/// Print stats about the diff
pub fn print_diff_stats(diff: &str) {
    let lines: Vec<&str> = diff.lines().collect();
    let added: usize = lines.iter().filter(|l| l.starts_with('+')).count();
    let removed: usize = lines.iter().filter(|l| l.starts_with('-')).count();
    let files: usize = lines.iter().filter(|l| l.starts_with("diff --git")).count();

    println!("📊 Changes: {} files, +{} lines, -{} lines", files, added, removed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_truncate_diff() {
        let long_diff = "a".repeat(1000);
        let truncated = truncate_diff(&long_diff, 100);
        assert!(truncated.len() < long_diff.len());
        assert!(truncated.contains("truncated"));
    }
}
