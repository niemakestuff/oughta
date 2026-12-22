//! Names are spelled out: no abbreviations, and an amount of time says its unit. Used by
//! `names_say_what_they_are` and `api_names_spelled_out`.

/// Abbreviations a name never uses: the word spelled out instead. Units of measure (`ms`) and the
/// names of standards (`iso`) aren't abbreviations here.
pub const ABBREVIATIONS: &[&str] = &[
    "arg", "args", "attr", "cfg", "cmd", "conf", "ctx", "cur", "curr", "def", "desc", "dir", "dst",
    "env", "err", "exe", "fn", "func", "idx", "impl", "info", "len", "max", "min", "msg", "num",
    "obj", "opt", "param", "params", "pos", "prev", "proc", "res", "ret", "src", "str", "tmp",
    "val", "var",
];

/// Words naming an amount of time, which a name only uses with its unit (`timeout_in_ms`).
pub const TIME_AMOUNTS: &[&str] = &["timeout", "duration", "delay", "interval", "elapsed"];

/// The lowercase words of a `snake_case`, `kebab-case` or `CamelCase` name.
pub fn words(name: &str) -> Vec<String> {
    let mut out = Vec::new();
    for part in name.split(['_', '-']).filter(|p| !p.is_empty()) {
        let mut word = String::new();
        for c in part.chars() {
            if c.is_ascii_uppercase() && !word.is_empty() {
                out.push(std::mem::take(&mut word));
            }
            word.push(c.to_ascii_lowercase());
        }
        out.push(word);
    }
    out
}

/// How `name` isn't spelled out, if it isn't: an abbreviation, or an amount of time without its
/// unit.
pub fn spelling_problem(name: &str) -> Option<String> {
    let words = words(name);
    if let Some(w) = words.iter().find(|w| ABBREVIATIONS.contains(&w.as_str())) {
        return Some(format!("`{name}` abbreviates: spell out `{w}`"));
    }
    let amount = words.iter().any(|w| TIME_AMOUNTS.contains(&w.as_str()));
    if amount && !words.windows(2).any(|p| p[0] == "in") {
        return Some(format!(
            "`{name}` is an amount of time: say its unit, as in timeout_in_ms"
        ));
    }
    None
}
