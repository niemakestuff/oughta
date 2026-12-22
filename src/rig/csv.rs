//! `csv.decode`: CSV text as rows of strings, read as RFC 4180 describes.

use starlark::environment::GlobalsBuilder;
use starlark::starlark_module;

use crate::rig::rig_error;

/// Adds the namespace `csv` to the globals.
pub fn register(globals: &mut GlobalsBuilder) {
    globals.namespace("csv", csv_members);
}

#[starlark_module]
fn csv_members(builder: &mut GlobalsBuilder) {
    /// The rows of CSV text, each a list of its fields as strings.
    fn decode(#[starlark(require = pos)] text: &str) -> starlark::Result<Vec<Vec<String>>> {
        decode_rows(text)
            .map_err(|(line, message)| rig_error(&format!("csv.decode: line {line}: {message}")))
    }
}

/// The rows of `text`, or the line (from 1) and what's wrong there. Fields are separated by
/// commas; a line ends with LF or CRLF, and the last line end adds no row. A field that starts
/// with a quote ends at the next quote that isn't written twice, and holds everything up to it as
/// written: commas, line ends, and a quote for each pair.
fn decode_rows(text: &str) -> Result<Vec<Vec<String>>, (usize, String)> {
    let chars: Vec<char> = text
        .strip_prefix('\u{feff}')
        .unwrap_or(text)
        .chars()
        .collect();
    // The length of the line end at `i`, 0 if there's none.
    let line_end = |i: usize| match chars.get(i..) {
        Some(['\n', ..]) => 1,
        Some(['\r', '\n', ..]) => 2,
        _ => 0,
    };
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut line = 1;
    let mut i = 0;
    while i < chars.len() {
        let mut field = String::new();
        if chars[i] == '"' {
            let start = line;
            i += 1;
            loop {
                match chars.get(i..) {
                    Some(['"', '"', ..]) => {
                        field.push('"');
                        i += 2;
                    }
                    Some(['"', ..]) => {
                        i += 1;
                        break;
                    }
                    Some([c, ..]) => {
                        if *c == '\n' {
                            line += 1;
                        }
                        field.push(*c);
                        i += 1;
                    }
                    _ => {
                        let why = "a quoted field starting on this line is never closed";
                        return Err((start, why.into()));
                    }
                }
            }
            if let Some(&c) = chars.get(i)
                && c != ','
                && line_end(i) == 0
            {
                return Err((
                    line,
                    format!(
                        "`{}` after the closing quote of a field: write a quote in a quoted field twice",
                        c.escape_debug()
                    ),
                ));
            }
        } else {
            while let Some(&c) = chars.get(i)
                && c != ','
                && line_end(i) == 0
            {
                if c == '"' {
                    let why = "a quote in a field that doesn't start with one: quote the whole field and write each quote in it twice";
                    return Err((line, why.into()));
                }
                field.push(c);
                i += 1;
            }
        }
        row.push(field);
        if chars.get(i) == Some(&',') {
            i += 1;
            // A comma at the very end leaves one more, empty field.
            if i == chars.len() {
                row.push(String::new());
            }
        } else {
            i += line_end(i);
            line += 1;
            rows.push(std::mem::take(&mut row));
        }
    }
    if !row.is_empty() {
        rows.push(row);
    }
    Ok(rows)
}
