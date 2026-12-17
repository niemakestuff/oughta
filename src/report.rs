//! Human output: aligned lines with a symbol, a label, an indented name and a detail.

use std::io::Write;

use anstyle::{AnsiColor, Style};

use crate::error::{Error, Result};
use crate::verdict::VerdictKind;

pub struct Line {
    pub symbol: &'static str,
    pub label: String,
    pub name: String,
    pub indent: usize,
    pub detail: String,
    /// Further lines shown under this one, indented.
    pub extra: Vec<String>,
    pub style: Style,
}

fn color(c: AnsiColor) -> Style {
    Style::new().fg_color(Some(c.into()))
}

impl Line {
    pub fn verdict(kind: VerdictKind, name: &str, indent: usize, detail: &str) -> Line {
        let (symbol, style) = match kind {
            VerdictKind::Pass => ("✓", color(AnsiColor::Green)),
            VerdictKind::Fail => ("✗", color(AnsiColor::Red)),
            VerdictKind::Error => ("✗", color(AnsiColor::Red)),
            VerdictKind::Unknown => ("?", color(AnsiColor::Yellow)),
        };
        Line::styled(symbol, kind.name(), name, indent, detail, style)
    }
    pub fn drift(label: &str, name: &str, indent: usize, detail: &str) -> Line {
        Line::styled("!", label, name, indent, detail, color(AnsiColor::Yellow))
    }
    pub fn wip(name: &str, indent: usize, detail: &str) -> Line {
        Line::styled("-", "WIP", name, indent, detail, Style::new().dimmed())
    }
    pub fn plain(
        symbol: &'static str,
        label: &str,
        name: &str,
        indent: usize,
        detail: &str,
    ) -> Line {
        Line::styled(symbol, label, name, indent, detail, Style::new())
    }
    pub fn note(text: &str) -> Line {
        Line::styled("", "", text, 0, "", Style::new())
    }
    pub fn styled(
        symbol: &'static str,
        label: &str,
        name: &str,
        indent: usize,
        detail: &str,
        style: Style,
    ) -> Line {
        Line {
            symbol,
            label: label.to_string(),
            name: name.to_string(),
            indent,
            detail: detail.to_string(),
            extra: Vec::new(),
            style,
        }
    }
}

pub fn print_lines(out: &mut dyn Write, lines: &[Line]) -> Result<()> {
    let width = lines
        .iter()
        .filter(|l| !l.symbol.is_empty())
        .map(|l| 2 * l.indent + l.name.chars().count())
        .max()
        .unwrap_or(0);
    let mut text = String::new();
    for l in lines {
        if l.symbol.is_empty() {
            text.push_str(&format!("{}\n", l.name));
            continue;
        }
        let name = format!("{}{}", "  ".repeat(l.indent), l.name);
        let head = format!("{} {:<8}", l.symbol, l.label);
        let row = if l.detail.is_empty() {
            format!("{head} {name}")
        } else {
            format!("{head} {name:<width$}  {}", l.detail)
        };
        text.push_str(&format!(
            "{}{}{}\n",
            l.style.render(),
            row,
            l.style.render_reset()
        ));
        for extra in &l.extra {
            for (n, piece) in extra.lines().enumerate() {
                let pad = if n == 0 { 11 } else { 13 };
                text.push_str(&format!(
                    "{}{}{}\n",
                    " ".repeat(pad),
                    "  ".repeat(l.indent),
                    piece
                ));
            }
        }
    }
    out.write_all(text.as_bytes())
        .map_err(|e| Error::io("<stdout>", e))
}

/// `5m ago`, `2h ago`, `3d ago`.
pub fn ago(then: &jiff::Timestamp) -> String {
    let secs = jiff::Timestamp::now().as_second() - then.as_second();
    let secs = secs.max(0);
    if secs < 60 {
        format!("{secs}s ago")
    } else if secs < 3600 {
        format!("{}m ago", secs / 60)
    } else if secs < 86400 {
        format!("{}h ago", secs / 3600)
    } else {
        format!("{}d ago", secs / 86400)
    }
}
