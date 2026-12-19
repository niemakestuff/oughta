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
            // A name can come from the project: a rig folder's.
            name: printable(name),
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
    // Labels take 8 characters, or more when one shown is longer (`DRILL PASS`).
    let label_width = lines
        .iter()
        .filter(|l| !l.symbol.is_empty())
        .map(|l| l.label.chars().count())
        .fold(8, usize::max);
    let mut text = String::new();
    for l in lines {
        if l.symbol.is_empty() {
            text.push_str(&format!("{}\n", l.name));
            continue;
        }
        let name = format!("{}{}", "  ".repeat(l.indent), l.name);
        let head = format!("{} {:<label_width$}", l.symbol, l.label);
        let row = if l.detail.is_empty() {
            format!("{head} {name}")
        } else {
            format!("{head} {name:<width$}  {}", printable(&l.detail))
        };
        text.push_str(&format!(
            "{}{}{}\n",
            l.style.render(),
            row,
            l.style.render_reset()
        ));
        for extra in &l.extra {
            for (n, piece) in printable(extra).lines().enumerate() {
                let pad = label_width + if n == 0 { 3 } else { 5 };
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

/// `text` without escape sequences, control characters other than newlines and tabs, or
/// bidirectional controls, so a probe's reason or printed output can't color, move or clear the
/// screen or reorder how a line reads. JSON keeps them.
pub fn printable(text: &str) -> String {
    anstream::adapter::strip_str(text)
        .to_string()
        .chars()
        .filter(|&c| c == '\n' || c == '\t' || !(c.is_control() || is_bidi_control(c)))
        .collect()
}

/// The bidirectional controls, which reorder how the text around them reads.
fn is_bidi_control(c: char) -> bool {
    matches!(c, '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// A duration in milliseconds as seconds to a tenth, halves up: `1.2s`. Whole numbers, since a
/// float rounds a half it can't hold exactly (0.15) one way and one it can (0.25) the other.
pub fn seconds(ms: u64) -> String {
    let tenths = ms / 100 + u64::from(ms % 100 >= 50);
    format!("{}.{}s", tenths / 10, tenths % 10)
}

/// `5m ago`, `2h ago`, `3d ago`.
pub fn ago(then: &jiff::Timestamp) -> String {
    age(jiff::Timestamp::now(), *then)
}

/// The age of `then` at `now`, in the largest whole unit, rounded down; never negative.
fn age(now: jiff::Timestamp, then: jiff::Timestamp) -> String {
    // Whole seconds of the exact difference: whole seconds of each time can differ by one more.
    let secs = now.duration_since(then).as_secs().max(0);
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

#[cfg(all(test, rigs))]
#[path = "../.oughta/shared/rust/unit/report.rs"]
mod unit_helpers;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/ages_in_largest_whole_unit/unit.rs"]
mod ages_in_largest_whole_unit;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/ages_never_negative/unit.rs"]
mod ages_never_negative;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/human_lines_are_aligned_columns/unit.rs"]
mod human_lines_are_aligned_columns;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/lines_without_detail_end_at_the_name/unit.rs"]
mod lines_without_detail_end_at_the_name;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/notes_stay_outside_the_columns/unit.rs"]
mod notes_stay_outside_the_columns;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/text_under_a_line_is_not_colored/unit.rs"]
mod text_under_a_line_is_not_colored;
