use super::*;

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
    // Bidirectional controls, which reorder how a line reads, are dropped too; other text stays.
    let mut line = Line::verdict(VerdictKind::Fail, "x", 0, "0.1s");
    line.extra
        .push("a\u{202e}b\u{2066}c\u{2069}d\u{200f}e\u{061c}f\u{200e}g\u{202a}h\u{2068}é".into());
    let mut out = Vec::new();
    print_lines(&mut out, &[line]).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert_eq!(
        text.lines().nth(1),
        Some("           abcdefghé"),
        "{text:?}"
    );
}
