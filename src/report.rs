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

/// `text` without escape sequences or control characters other than newlines and tabs, so a
/// probe's reason or printed output can't color, move or clear the screen. JSON keeps them.
fn printable(text: &str) -> String {
    anstream::adapter::strip_str(text)
        .to_string()
        .chars()
        .filter(|&c| c == '\n' || c == '\t' || !c.is_control())
        .collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn human_lines_are_aligned_columns() {
        let mut top = Line::verdict(VerdictKind::Pass, "app", 0, "");
        top.extra.push("one\ntwo".into());
        let mut deep = Line::drift("MISSING", "refund_window", 2, "not locked yet");
        deep.extra.push("under".into());
        let lines = [
            top,
            Line::verdict(VerdictKind::Fail, "x", 1, "1.2s"),
            deep,
            Line::note(""),
            Line::note("summary"),
        ];
        let mut out = Vec::new();
        print_lines(&mut out, &lines).unwrap();
        // Colors aside (anstream strips them when they're off).
        let text = anstream::adapter::strip_str(&String::from_utf8(out).unwrap()).to_string();
        // The widest name with its indent is "    refund_window" (17 characters).
        let expected = [
            "✓ PASS     app",
            "           one",
            "             two",
            "✗ FAIL       x                1.2s",
            "! MISSING      refund_window  not locked yet",
            "               under",
            "",
            "summary",
        ];
        assert_eq!(text, expected.join("\n") + "\n");
    }

    #[test]
    fn longer_labels_widen_the_label_column() {
        let mut pass = Line::verdict(VerdictKind::Pass, "alpha", 0, "");
        pass.label = "DRILL PASS".into();
        let mut fail = Line::verdict(VerdictKind::Fail, "b", 0, "");
        fail.label = "DRILL FAIL".into();
        fail.extra.push("case 1\nmore".into());
        let text = plain(&[pass, fail, Line::drift("MISSING", "c", 0, "not locked yet")]);
        let expected = [
            "✓ DRILL PASS alpha",
            "✗ DRILL FAIL b",
            "             case 1",
            "               more",
            "! MISSING    c      not locked yet",
        ];
        assert_eq!(text, expected.join("\n") + "\n");
    }

    #[test]
    fn ages_in_largest_whole_unit() {
        let now = jiff::Timestamp::now();
        let before = |secs: i64| ago(&(now - jiff::SignedDuration::from_secs(secs)));
        assert_eq!(before(0), "0s ago");
        assert_eq!(before(59), "59s ago");
        assert_eq!(before(60), "1m ago");
        assert_eq!(before(3599), "59m ago");
        assert_eq!(before(3600), "1h ago");
        assert_eq!(before(86399), "23h ago");
        assert_eq!(before(86400), "1d ago");
        assert_eq!(before(10 * 86400 + 86399), "10d ago");
        // Rounded down from the exact time, whatever the fractions of a second.
        let at = |ms: i64| jiff::Timestamp::from_millisecond(ms).unwrap();
        for (now, then, expected) in [
            (100_300, 40_800, "59s ago"),
            (100_999, 41_000, "59s ago"),
            (3_700_100, 100_500, "59m ago"),
            (86_400_200, 200_201, "23h ago"),
            (172_800_000, 86_400_001, "23h ago"),
            (100_000, 100_500, "0s ago"),
        ] {
            assert_eq!(age(at(now), at(then)), expected, "{now} {then}");
        }
    }

    #[test]
    fn ages_never_negative() {
        let now = jiff::Timestamp::now();
        for secs in [1, 30, 3600, 10 * 86400] {
            assert_eq!(
                ago(&(now + jiff::SignedDuration::from_secs(secs))),
                "0s ago"
            );
        }
    }

    fn plain(lines: &[Line]) -> String {
        let mut out = Vec::new();
        print_lines(&mut out, lines).unwrap();
        anstream::adapter::strip_str(&String::from_utf8(out).unwrap()).to_string()
    }

    #[test]
    fn lines_without_detail_end_at_the_name() {
        let text = plain(&[
            Line::verdict(VerdictKind::Pass, "a", 0, ""),
            Line::verdict(VerdictKind::Fail, "much_longer_name", 1, "0.1s"),
            Line::wip("b", 2, ""),
        ]);
        assert_eq!(
            text,
            "✓ PASS     a\n✗ FAIL       much_longer_name  0.1s\n- WIP          b\n"
        );
    }

    #[test]
    fn notes_stay_outside_the_columns() {
        let long = "x".repeat(200);
        let text = plain(&[
            Line::verdict(VerdictKind::Pass, "ab", 0, "0.1s"),
            Line::note(""),
            Line::note(&long),
        ]);
        assert_eq!(text, format!("✓ PASS     ab  0.1s\n\n{long}\n"));
    }

    #[test]
    fn text_under_a_line_is_not_colored() {
        let mut line = Line::verdict(VerdictKind::Error, "x", 1, "0.1s");
        line.extra.push("(why)\nmore".into());
        let mut out = Vec::new();
        print_lines(&mut out, &[line]).unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text:?}");
        assert!(
            lines[0].starts_with('\x1b') && lines[0].ends_with("\x1b[0m"),
            "{text:?}"
        );
        assert_eq!(&lines[1..], ["             (why)", "               more"]);
        // Escape codes and control characters a probe gave are dropped, not passed on: an
        // unclosed color, a screen clear, a cursor move, a title, a carriage return, a bell, DEL
        // and a C1 control.
        let mut line = Line::verdict(VerdictKind::Fail, "x", 0, "0.1s");
        line.extra.push(
            "\x1b[31mred\x1b[2J\x1b[Hcleared\x1b]0;title\x07\r\x07bell\x7f\u{9b}31m\ttab\nnext\x1b[0"
                .into(),
        );
        let mut out = Vec::new();
        print_lines(&mut out, &[line]).unwrap();
        let text = String::from_utf8(out).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            &lines[1..],
            ["           redclearedbell31m\ttab", "             next"],
            "{text:?}"
        );
    }
}
