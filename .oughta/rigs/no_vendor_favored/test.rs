use crate::common::{markdown_files, root};
use std::path::{Path, PathBuf};

/// Names of AI vendors, agent products and models, matched in any letter case.
const VENDORS: &[&str] = &[
    "claude",
    "anthropic",
    "openai",
    "chatgpt",
    "gpt-",
    "codex",
    "copilot",
    "gemini",
    "ollama",
    "mistral",
    "llama",
];

/// Text in `src/` that names a vendor only as an example: the `oughta init` hint about agent
/// files other than AGENTS.md.
const EXAMPLES_IN_SRC: &[&str] = &["(for example CLAUDE.md)", "with a CLAUDE.md symlink"];

fn names_vendor(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    VENDORS.iter().copied().find(|v| lower.contains(v))
}

fn is_vendor(text: &str) -> bool {
    let lower = text.trim().to_lowercase();
    VENDORS.iter().any(|v| lower == *v)
}

/// The string literals of Starlark `code`: (line, value, whether it's in a `def` signature, so a
/// parameter default). Comments are skipped; triple-quoted strings are read whole.
fn strings(code: &str) -> Vec<(usize, String, bool)> {
    let chars: Vec<char> = code.chars().collect();
    let (mut i, mut line) = (0, 1);
    let (mut in_def, mut depth) = (false, 0);
    let mut word = String::new();
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_alphanumeric() || c == '_' {
            word.push(c);
            i += 1;
            continue;
        }
        if word == "def" {
            in_def = true;
            depth = 0;
        }
        word.clear();
        match c {
            '\n' => line += 1,
            '#' => {
                while i < chars.len() && chars[i] != '\n' {
                    i += 1;
                }
                continue;
            }
            '(' if in_def => depth += 1,
            ')' if in_def => {
                depth -= 1;
                if depth == 0 {
                    in_def = false;
                }
            }
            '"' | '\'' => {
                let start = line;
                let triple = chars.get(i + 1) == Some(&c) && chars.get(i + 2) == Some(&c);
                i += if triple { 3 } else { 1 };
                let mut value = String::new();
                while i < chars.len() {
                    let d = chars[i];
                    if d == '\\' {
                        value.push(d);
                        if let Some(&e) = chars.get(i + 1) {
                            value.push(e);
                        }
                        i += 2;
                        continue;
                    }
                    if d == '\n' {
                        if !triple {
                            break;
                        }
                        line += 1;
                    }
                    if d == c
                        && (!triple
                            || (chars.get(i + 1) == Some(&c) && chars.get(i + 2) == Some(&c)))
                    {
                        i += if triple { 3 } else { 1 };
                        break;
                    }
                    value.push(d);
                    i += 1;
                }
                out.push((start, value, in_def));
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    out
}

/// The `python` code blocks of a Markdown page, each with the line its code starts on.
fn python_blocks(page: &str) -> Vec<(usize, String)> {
    let mut blocks = Vec::new();
    let mut current: Option<(usize, String)> = None;
    for (n, line) in page.lines().enumerate() {
        let fence = line.trim_start().starts_with("```");
        match current.take() {
            Some(block) if fence => blocks.push(block),
            Some((start, mut code)) => {
                code.push_str(line);
                code.push('\n');
                current = Some((start, code));
            }
            None if line.trim() == "```python" => current = Some((n + 2, String::new())),
            None => {}
        }
    }
    blocks
}

/// Every vendor default or requirement in Starlark `code`: a parameter default naming a vendor,
/// or a string that is a vendor's name alone, such as a command to run.
fn favored(code: &str) -> Vec<(usize, String)> {
    strings(code)
        .into_iter()
        .filter(|(_, value, in_def)| (*in_def && names_vendor(value).is_some()) || is_vendor(value))
        .map(|(line, value, _)| (line, value))
        .collect()
}

fn files(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, extension, out);
        } else if path.extension().is_some_and(|e| e == extension) {
            out.push(path);
        }
    }
}

fn rel(path: &Path) -> String {
    path.strip_prefix(root()).unwrap().display().to_string()
}

#[test]
fn no_vendor_favored() {
    // What counts as favoring a vendor, and what doesn't.
    let rig = "# JUDGE is any command, for example `claude` (Claude Code).\n\
        MODEL = \"claude-opus-5-5\"    # an example value\n\
        def probe(ctx: ProbeContext, JUDGE: str = \"\") -> Verdict:\n    return run(\"x\")\n";
    assert_eq!(favored(rig), vec![]);
    let favoring = [
        "def probe(ctx: ProbeContext, JUDGE: str = \"claude\") -> Verdict:\n",
        "def probe(\n    ctx: ProbeContext,\n    MODEL: str = \"gpt-5\",\n) -> Verdict:\n",
        "JUDGE = 'Codex'\n",
        "r = ctx.run_command([\"gemini\", \"-p\", prompt])\n",
    ];
    for code in favoring {
        assert_eq!(favored(code).len(), 1, "{code}");
    }
    assert_eq!(
        favored("X = \"\"\"a \"claude\" b\n\"\"\"\n# \"claude\"\n"),
        vec![]
    );
    assert_eq!(
        favored("A = \"x\\\"\"\nB = \"ollama\"\n"),
        vec![(2, "ollama".into())]
    );
    let page = "`\"claude\"`\n\n```python\nJUDGE = \"claude\"\n```\n\n```text\n\"claude\"\n```\n";
    assert_eq!(
        python_blocks(page),
        vec![(4, "JUDGE = \"claude\"\n".into())]
    );

    let mut found = Vec::new();
    let mut rigs = Vec::new();
    files(&root().join("examples"), "star", &mut rigs);
    for file in rigs {
        let code = std::fs::read_to_string(&file).unwrap();
        for (line, value) in favored(&code) {
            found.push(format!("{}:{line}: {value:?}", rel(&file)));
        }
    }
    let mut pages = Vec::new();
    markdown_files(&root().join("docs"), &mut pages);
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for (start, code) in python_blocks(&text) {
            for (line, value) in favored(&code) {
                found.push(format!("{}:{}: {value:?}", rel(&page), start + line - 1));
            }
        }
    }
    let mut sources = Vec::new();
    files(&root().join("src"), "rs", &mut sources);
    for file in sources {
        let text = std::fs::read_to_string(&file).unwrap();
        for (n, line) in text.lines().enumerate() {
            let line = EXAMPLES_IN_SRC
                .iter()
                .fold(line.to_string(), |l, e| l.replace(e, ""));
            if let Some(name) = names_vendor(&line) {
                found.push(format!("{}:{}: {name}", rel(&file), n + 1));
            }
        }
    }
    assert!(found.is_empty(), "a vendor favored: {found:#?}");
}
