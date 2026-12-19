//! Command examples in the docs run: the cases in tests/cmd/, among them the README's run and
//! status example, and any `console` block in the README and docs.

mod common;

/// Whether `text`, Markdown or a `.trycmd` file, holds a command trycmd runs: a `$ ` line in a
/// fenced block that is plain, `console` or `trycmd`.
fn has_command(text: &str) -> bool {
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

#[test]
fn docs_examples_run() {
    // What counts as a case, and what doesn't.
    assert!(has_command("```console\n$ oughta run\n```\n"));
    assert!(has_command("```\n$ oughta run\n```\n"));
    assert!(!has_command("```text\n$ oughta run\n```\n"));
    assert!(!has_command("$ oughta run\n"));
    assert!(!has_command("```console\noughta run\n```\n"));
    assert!(!has_command("```text\n```\n$ oughta run\n"));
    let root = common::root();
    let mut cases = Vec::new();
    for entry in std::fs::read_dir(root.join("tests/cmd")).unwrap() {
        let path = entry.unwrap().path();
        let rel = format!("tests/cmd/{}", path.file_name().unwrap().to_string_lossy());
        // A case file that holds no command would pass having run nothing.
        match path.extension().and_then(|e| e.to_str()) {
            Some("toml") => assert!(
                common::file(&rel)
                    .lines()
                    .any(|l| l.starts_with("args = [\"")),
                "{rel} holds no command"
            ),
            Some("trycmd") => assert!(has_command(&common::file(&rel)), "{rel} holds no case"),
            _ => continue,
        }
        cases.push(rel);
    }
    assert!(
        cases.contains(&"tests/cmd/readme.trycmd".to_string()),
        "{cases:?}"
    );
    // A console block in the README or the docs runs too.
    let mut pages = vec![root.join("README.md")];
    common::markdown_files(&root.join("docs"), &mut pages);
    for page in pages {
        if has_command(&std::fs::read_to_string(&page).unwrap()) {
            cases.push(
                page.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
            );
        }
    }
    let tests = trycmd::TestCases::new();
    tests.register_bin("oughta", common::bin());
    for case in &cases {
        tests.case(case);
    }
}

/// The README's run and status example as tests/cmd/readme.trycmd runs it: each command and the
/// lines it prints, times as `T`.
fn readme_case() -> Vec<String> {
    let mut lines = Vec::new();
    let mut inside = false;
    for line in common::file("tests/cmd/readme.trycmd").lines() {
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
fn copy_dir(from: &std::path::Path, to: &std::path::Path) {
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
fn without_times(text: &str) -> String {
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
fn demo_lines(svg: &str) -> Vec<String> {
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

#[test]
fn readme_example_output_is_real() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).unwrap();
    assert!(readme.contains("<img src=\".github/readme/demo.svg\""));
    let svg = std::fs::read_to_string(root.join(".github/readme/demo.svg")).unwrap();
    let lines = demo_lines(&svg);
    // docs_examples_run runs the same example as a trycmd case.
    let shown: Vec<String> = lines.iter().map(|l| without_times(l)).collect();
    assert_eq!(
        readme_case(),
        shown,
        "tests/cmd/readme.trycmd isn't the README's example"
    );
    let dir = tempfile::tempdir().unwrap();
    copy_dir(&root.join("tests/cmd/readme.in"), dir.path());
    // Each command the animation types, followed by its output up to the next command.
    let commands: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("$ oughta "))
        .collect();
    assert_eq!(commands.len(), 2, "{lines:#?}");
    for (n, &at) in commands.iter().enumerate() {
        let end = commands.get(n + 1).copied().unwrap_or(lines.len());
        let mut shown = lines[at + 1..end].join("\n").trim_end().to_string();
        shown.push('\n');
        let args: Vec<&str> = lines[at]["$ oughta ".len()..].split(' ').collect();
        let out = assert_cmd::Command::new(common::bin())
            .args(&args)
            .current_dir(dir.path())
            .env_remove("OUGHTA_IS_RUNNING")
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert_eq!(
            without_times(&String::from_utf8_lossy(&out.stdout)),
            without_times(&shown),
            "oughta {args:?}"
        );
    }
}
