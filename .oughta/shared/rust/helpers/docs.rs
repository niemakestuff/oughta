//! Helpers of the native tests from tests/docs.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;

/// Whether `text`, Markdown or a `.trycmd` file, holds a command trycmd runs: a `$ ` line in a
/// fenced block that is plain, `console` or `trycmd`.
pub(crate) fn has_command(text: &str) -> bool {
    let mut runnable = None;
    for line in text.lines() {
        if let Some(info) = line.trim_start().strip_prefix("```") {
            runnable = match runnable {
                None => Some(matches!(info.trim(), "" | "console" | "trycmd")),
                Some(_) => None,
            };
        } else if runnable == Some(true) && line.starts_with("$ ") {
            return true;
        }
    }
    false
}

/// The README's run and status example as .oughta/shared/rust/cmd/readme.trycmd runs it: each
/// command and the lines it prints, times as `T`.
pub(crate) fn readme_case() -> Vec<String> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in common::file(".oughta/shared/rust/cmd/readme.trycmd").lines() {
        if line.starts_with("```") {
            inside = !inside;
        } else if inside && !line.starts_with("? ") {
            lines.push(line.replace("[..]s", "T"));
        }
    }
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    lines
}

/// Copies a directory tree.
pub(crate) fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let p = e.unwrap().path();
        let target = to.join(p.file_name().unwrap());
        if p.is_dir() {
            copy_dir(&p, &target);
        } else {
            std::fs::copy(&p, &target).unwrap();
        }
    }
}

/// Times like `0.2s` vary; everything else in the README's example output is exact.
pub(crate) fn without_times(text: &str) -> String {
    let mut out = String::new();
    for word in text.split_inclusive(char::is_whitespace) {
        let w = word.trim_end();
        let is_time = w.ends_with('s')
            && w.len() > 1
            && w[..w.len() - 1]
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.');
        out.push_str(if is_time { "T" } else { w });
        out.push_str(&word[w.len()..]);
    }
    out
}

/// The README's terminal animation, as text: one line per row of `demo.svg`.
/// Rows start at y = 64, 22 apart; columns start at x = 24, 8.43 apart (gen_demo.py).
pub(crate) fn demo_lines(svg: &str) -> Vec<String> {
    let mut rows: Vec<Vec<char>> = Vec::new();
    for element in svg.split("<text ").skip(1) {
        let attr = |name: &str| -> f64 {
            let start = element.find(&format!("{name}=\"")).unwrap() + name.len() + 2;
            element[start..start + element[start..].find('"').unwrap()]
                .parse()
                .unwrap()
        };
        let (x, y) = (attr("x"), attr("y"));
        if y < 64.0 {
            continue; // the title bar
        }
        let open = element.find('>').unwrap() + 1;
        let text = element[open..element.find("</text>").unwrap()]
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&amp;", "&");
        let row = ((y - 64.0) / 22.0).round() as usize;
        let col = ((x - 24.0) / 8.43).round() as usize;
        if rows.len() <= row {
            rows.resize(row + 1, Vec::new());
        }
        let line = &mut rows[row];
        for (i, c) in text.chars().enumerate() {
            if line.len() <= col + i {
                line.resize(col + i + 1, ' ');
            }
            line[col + i] = c;
        }
    }
    rows.iter()
        .map(|r| r.iter().collect::<String>().trim_end().to_string())
        .collect()
}
