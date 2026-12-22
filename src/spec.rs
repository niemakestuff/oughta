//! The spec: every `oughts/**/*.yaml` loaded as one tree of oughts.

use std::collections::HashMap;
use std::fmt;
use std::path::{Path, PathBuf};

use indexmap::IndexMap;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde_saphyr::Spanned;

use crate::error::{Error, Result};
use crate::hash;
use crate::project::slash_relative;

/// Where an ought is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    Dir(PathBuf),
    File(PathBuf),
    Key { file: PathBuf, line: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Checked {
    Always,
    Prose(String),
}

impl Checked {
    pub fn text(&self) -> &str {
        match self {
            Checked::Always => "always",
            Checked::Prose(text) => text,
        }
    }
}

/// One ought, in a flat list in tree order.
#[derive(Debug, Clone)]
pub struct Ought {
    pub name: String,
    pub intent: String,
    /// `Some` for a concrete ought.
    pub checked: Option<Checked>,
    /// The ought whose `wip: true` makes this one WIP: itself or an ancestor.
    pub wip_via: Option<usize>,
    pub parent: Option<usize>,
    pub depth: usize,
    pub children: Vec<usize>,
    pub source: Source,
}

impl Ought {
    pub fn is_concrete(&self) -> bool {
        self.checked.is_some()
    }
    pub fn is_wip(&self) -> bool {
        self.wip_via.is_some()
    }
}

#[derive(Debug, Default)]
pub struct Spec {
    /// Every ought in tree order; parents come before their children.
    pub oughts: Vec<Ought>,
    pub index: HashMap<String, usize>,
    /// Project root, for displaying locations.
    root: PathBuf,
}

impl Spec {
    /// Loads `oughts/` under `root`. A missing or empty `oughts/` is an empty spec; a file is E0314,
    /// or E0315 if it's a link git checked out as a file.
    pub fn load(root: &Path) -> Result<Spec> {
        let mut loader = Loader {
            spec: Spec {
                root: root.to_path_buf(),
                ..Spec::default()
            },
        };
        let dir = root.join("oughts");
        refuse_dangling(&dir)?;
        refuse_oughts_file(root)?;
        if dir.is_dir() {
            for entry in sorted_entries(&dir)? {
                loader.entry(&entry, None, 0)?;
            }
        }
        Ok(loader.spec)
    }

    pub fn get(&self, name: &str) -> Option<&Ought> {
        self.index_of(name).map(|i| &self.oughts[i])
    }

    pub fn index_of(&self, name: &str) -> Option<usize> {
        self.index.get(name).copied()
    }

    pub fn roots(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.oughts.len()).filter(|&i| self.oughts[i].parent.is_none())
    }

    /// Every concrete ought at or under `i`, in spec order.
    pub fn concrete_under(&self, i: usize) -> Vec<usize> {
        let mut out = Vec::new();
        self.collect_concrete(i, &mut out);
        out
    }

    fn collect_concrete(&self, i: usize, out: &mut Vec<usize>) {
        if self.oughts[i].is_concrete() {
            out.push(i);
        }
        for &c in &self.oughts[i].children {
            self.collect_concrete(c, out);
        }
    }

    /// `i` and every ought under it, in tree order.
    pub fn subtree(&self, i: usize) -> Vec<usize> {
        let mut out = vec![i];
        for &c in &self.oughts[i].children {
            out.extend(self.subtree(c));
        }
        out
    }

    /// Every concrete ought, in spec order.
    pub fn concrete(&self) -> Vec<usize> {
        (0..self.oughts.len())
            .filter(|&i| self.oughts[i].is_concrete())
            .collect()
    }

    /// Targets → the concrete oughts under them, in spec order, each once. No targets: all.
    pub fn resolve(&self, targets: &[String]) -> Result<Vec<usize>> {
        if targets.is_empty() {
            return Ok(self.concrete());
        }
        let mut selected = vec![false; self.oughts.len()];
        for i in self.target_indexes(targets)? {
            for c in self.concrete_under(i) {
                selected[c] = true;
            }
        }
        Ok((0..self.oughts.len()).filter(|&i| selected[i]).collect())
    }

    /// Checks that every target names an ought, returning their indexes.
    pub fn target_indexes(&self, targets: &[String]) -> Result<Vec<usize>> {
        targets
            .iter()
            .map(|t| {
                self.index
                    .get(t)
                    .copied()
                    .ok_or_else(|| Error::UnknownTarget(t.clone()))
            })
            .collect()
    }

    /// `intent_hash` and `checked_hash` of a concrete ought.
    pub fn prose_hashes(&self, i: usize) -> (String, String) {
        let ought = &self.oughts[i];
        let checked = ought.checked.as_ref().map(Checked::text).unwrap_or("");
        (hash::prose(&ought.intent), hash::prose(checked))
    }

    /// `oughts/app/x.yaml:3`, for messages.
    pub fn location(&self, i: usize) -> String {
        location(&self.root, &self.oughts[i].source)
    }
}

fn location(root: &Path, source: &Source) -> String {
    match source {
        Source::Dir(p) => format!("{}/", slash_relative(p, root)),
        Source::File(p) => slash_relative(p, root),
        Source::Key { file, line } => format!("{}:{line}", slash_relative(file, root)),
    }
}

struct Loader {
    spec: Spec,
}

impl Loader {
    /// Adds a directory or file under `oughts/` (and everything in it) as an ought.
    fn entry(&mut self, path: &Path, parent: Option<usize>, depth: usize) -> Result<()> {
        let file_name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if path.is_dir() {
            if !contains_yaml(path)? {
                return Ok(());
            }
            let at = location(&self.spec.root, &Source::Dir(path.to_path_buf()));
            check_name(&file_name, &at, true)?;
            let i = self.push(Ought {
                name: file_name,
                intent: String::new(),
                checked: None,
                wip_via: parent.and_then(|p| self.spec.oughts[p].wip_via),
                parent,
                depth,
                children: Vec::new(),
                source: Source::Dir(path.to_path_buf()),
            })?;
            for child in sorted_entries(path)? {
                self.entry(&child, Some(i), depth + 1)?;
            }
            return Ok(());
        }
        let at = location(&self.spec.root, &Source::File(path.to_path_buf()));
        if let Some(target) = link_target(path) {
            return Err(Error::SpecLinkAsFile { at, target });
        }
        if !is_yaml(path) {
            return Ok(());
        }
        let Some(name) = file_name.strip_suffix(".yaml") else {
            return Err(Error::SpecYml { at });
        };
        check_name(name, &at, true)?;
        let bytes = std::fs::read(path).map_err(|e| Error::io(path, e))?;
        let text = crate::fsutil::utf8(bytes).map_err(|line| Error::SpecYaml {
            at: format!("{at}:{line}"),
            message: "not UTF-8 text; save the file as UTF-8".into(),
        })?;
        // Checked before parsing: YAML can read a marker as text, in a quoted intent.
        if let Some(line) = crate::fsutil::conflict_marker_line(&text) {
            return Err(Error::SpecYaml {
                at: format!("{at}:{line}"),
                message:
                    "merge-conflict markers; resolve the conflict, then remove every marker line"
                        .into(),
            });
        }
        if is_only_comments(&text) {
            return Err(Error::SpecEmptyFile { at });
        }
        let node = parse(&text, &at)?;
        let RawNode::Map(map) = node else {
            return Err(Error::SpecNotAMap { at });
        };
        self.ought(
            name.to_string(),
            &map,
            Source::File(path.to_path_buf()),
            path,
            parent,
            depth,
        )
    }

    fn ought(
        &mut self,
        name: String,
        map: &IndexMap<Spanned<String>, Spanned<RawNode>>,
        source: Source,
        file: &Path,
        parent: Option<usize>,
        depth: usize,
    ) -> Result<()> {
        let at = location(&self.spec.root, &source);
        let mut intent = None;
        let mut checked = None;
        let mut own_wip = false;
        let mut children = Vec::new();
        for (key, value) in map {
            let key_at = location(
                &self.spec.root,
                &Source::Key {
                    file: file.to_path_buf(),
                    line: key.referenced.line(),
                },
            );
            match (key.value.as_str(), &value.value) {
                ("intent", RawNode::Text(t)) if !t.trim().is_empty() => intent = Some(t.clone()),
                ("intent", _) => {
                    return Err(Error::SpecIntent {
                        at: key_at,
                        name: name.clone(),
                        holds_itself: false,
                    });
                }
                ("checked", RawNode::Text(t)) if !t.trim().is_empty() => {
                    let normalized = hash::normalize(t);
                    if normalized == "always" {
                        checked = Some(Checked::Always);
                    } else if normalized.eq_ignore_ascii_case("always") {
                        return Err(Error::SpecChecked {
                            at: key_at,
                            name: name.clone(),
                            hint: "; write `always` exactly, in lowercase".into(),
                        });
                    } else {
                        checked = Some(Checked::Prose(t.clone()));
                    }
                }
                ("checked", _) => {
                    return Err(Error::SpecChecked {
                        at: key_at,
                        name: name.clone(),
                        hint: String::new(),
                    });
                }
                ("wip", RawNode::Bool(b)) => own_wip = *b,
                ("wip", _) => {
                    return Err(Error::SpecWip {
                        at: key_at,
                        name: name.clone(),
                    });
                }
                (_, RawNode::Map(child)) => children.push((key, child)),
                (k, _) => {
                    return Err(Error::SpecNotAField {
                        at: key_at,
                        key: k.to_string(),
                    });
                }
            }
        }
        let Some(intent) = intent else {
            // `a.yaml` holding `a:` with the fields under it: the file is already that ought.
            let holds_itself = matches!(source, Source::File(_))
                && children.iter().any(|(key, _)| key.value == name);
            return Err(Error::SpecIntent {
                at,
                name,
                holds_itself,
            });
        };
        if checked.is_some() && !children.is_empty() {
            return Err(Error::SpecCheckedAndChildren { at, name });
        }
        let parent_wip = parent.and_then(|p| self.spec.oughts[p].wip_via);
        let i = self.spec.oughts.len();
        let wip_via = own_wip.then_some(i).or(parent_wip);
        // A WIP abstract ought may be childless: it's still being planned.
        if checked.is_none() && children.is_empty() && wip_via.is_none() {
            return Err(Error::SpecNoChildren { at, name });
        }
        let i = self.push(Ought {
            name,
            intent,
            checked,
            wip_via,
            parent,
            depth,
            children: Vec::new(),
            source,
        })?;
        for (key, child) in children {
            let source = Source::Key {
                file: file.to_path_buf(),
                line: key.referenced.line(),
            };
            check_name(&key.value, &location(&self.spec.root, &source), false)?;
            self.ought(key.value.clone(), child, source, file, Some(i), depth + 1)?;
        }
        Ok(())
    }

    fn push(&mut self, ought: Ought) -> Result<usize> {
        let i = self.spec.oughts.len();
        if let Some(&other) = self.spec.index.get(&ought.name) {
            return Err(Error::SpecDuplicate {
                name: ought.name.clone(),
                first: self.spec.location(other),
                second: location(&self.spec.root, &ought.source),
            });
        }
        if let Some(p) = ought.parent {
            self.spec.oughts[p].children.push(i);
        }
        self.spec.index.insert(ought.name.clone(), i);
        self.spec.oughts.push(ought);
        Ok(i)
    }
}

const WINDOWS_RESERVED: [&str; 4] = ["con", "prn", "aux", "nul"];

/// The longest folder name file systems allow, in bytes; names are ASCII.
const MAX_NAME_LEN: usize = 255;

/// Whether `name` is made of `[a-z0-9_]` only, and isn't empty.
pub fn is_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

fn check_name(name: &str, at: &str, is_path: bool) -> Result<()> {
    if !is_name(name) {
        return Err(Error::SpecName {
            at: at.to_string(),
            name: name.to_string(),
        });
    }
    let numbered = |prefix: &str| {
        name.strip_prefix(prefix)
            .is_some_and(|n| n.len() == 1 && (b'1'..=b'9').contains(&n.as_bytes()[0]))
    };
    if WINDOWS_RESERVED.contains(&name) || numbered("com") || numbered("lpt") {
        return Err(Error::SpecReservedName {
            at: at.to_string(),
            name: name.to_string(),
            why: "it's reserved on Windows, and every name becomes a rig folder",
        });
    }
    // No file system has a longer folder name: no rig could ever be built for it.
    if name.len() > MAX_NAME_LEN {
        return Err(Error::SpecReservedName {
            at: at.to_string(),
            name: name.to_string(),
            why: "it's longer than 255 characters, and every name becomes a rig folder",
        });
    }
    if is_path && ["intent", "checked", "wip"].contains(&name) {
        return Err(Error::SpecReservedName {
            at: at.to_string(),
            name: name.to_string(),
            why: "it's a field name, so it can never be a key",
        });
    }
    // As a key it's already a YAML error; as a file or directory it would lock unreadably.
    if name == "null" {
        return Err(Error::SpecReservedName {
            at: at.to_string(),
            name: name.to_string(),
            why: "YAML reads it as no value, so it can never be a key in the spec or the lock",
        });
    }
    Ok(())
}

fn sorted_entries(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| Error::io(dir, e))?
        .map(|e| e.map(|e| e.path()).map_err(|e| Error::io(dir, e)))
        .collect::<Result<_>>()?;
    entries.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    let mut kept = Vec::with_capacity(entries.len());
    for entry in entries {
        if let (Ok(_), Err(e)) = (entry.symlink_metadata(), entry.metadata()) {
            // A link to nothing: an error if it could be an ought or a folder of them, since
            // read as missing its oughts would vanish and `oughta lock` would remove their rigs.
            // Any other name, such as an editor's mark (Emacs' `.#a.yaml`), holds no oughts.
            if could_hold_oughts(&entry) {
                return Err(Error::io(&entry, e));
            }
            continue;
        }
        kept.push(entry);
    }
    Ok(kept)
}

/// Whether a path is named like an ought or a folder of them: `NAME`, `NAME.yaml` or `NAME.yml`,
/// in any capitals.
fn could_hold_oughts(path: &Path) -> bool {
    let name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .to_ascii_lowercase();
    let stem = [".yaml", ".yml"]
        .iter()
        .find_map(|ext| name.strip_suffix(ext))
        .unwrap_or(&name);
    is_name(stem)
}

/// The target of a symbolic link that git checked out as a plain file, as it does with
/// `core.symlinks` off: a regular file named like an ought or a folder of them, whose whole
/// content is one line with no line break, naming a path that exists from the file's folder.
/// Read as a file, a folder link would hold no oughts, and `oughta lock` would drop them.
fn link_target(path: &Path) -> Option<String> {
    if !path.symlink_metadata().ok()?.is_file() || !could_hold_oughts(path) {
        return None;
    }
    let target = String::from_utf8(std::fs::read(path).ok()?).ok()?;
    let one_line = !target.is_empty() && !target.contains(['\n', '\r']);
    (one_line && path.parent()?.join(&target).exists()).then_some(target)
}

/// `oughts` as a file is E0314, or E0315 if it's a link git checked out as a file.
pub fn refuse_oughts_file(root: &Path) -> Result<()> {
    let dir = root.join("oughts");
    if !dir.exists() || dir.is_dir() {
        return Ok(());
    }
    match link_target(&dir) {
        Some(target) => Err(Error::SpecLinkAsFile {
            at: "oughts".into(),
            target,
        }),
        None => Err(Error::SpecOughtsFile),
    }
}

/// `oughts/` as a link to nothing is an error, not a missing, empty spec.
fn refuse_dangling(path: &Path) -> Result<()> {
    match (path.symlink_metadata(), path.metadata()) {
        (Ok(_), Err(e)) => Err(Error::io(path, e)),
        _ => Ok(()),
    }
}

/// Whether a directory holds a `.yaml` or `.yml` file (in any capitalization) anywhere below it,
/// or a link checked out as a file, which may stand for some.
fn contains_yaml(dir: &Path) -> Result<bool> {
    for entry in sorted_entries(dir)? {
        if entry.is_dir() {
            if contains_yaml(&entry)? {
                return Ok(true);
            }
        } else if is_yaml(&entry) || link_target(&entry).is_some() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the extension is `yaml` or `yml` in any capitalization: a spec file, or a misnamed one.
fn is_yaml(path: &Path) -> bool {
    path.file_name().is_some_and(|n| {
        let n = n.to_string_lossy().to_ascii_lowercase();
        n.ends_with(".yaml") || n.ends_with(".yml")
    })
}

/// Whether a file holds only blank lines, comments, `---` and `...`, after any byte order mark.
fn is_only_comments(text: &str) -> bool {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .all(|l| {
            // A marker ends at the line's end or at whitespace, which may be before a comment.
            let rest = ["---", "..."]
                .iter()
                .find_map(|m| l.strip_prefix(m))
                .filter(|r| r.is_empty() || r.starts_with(char::is_whitespace))
                .unwrap_or(l)
                .trim_start();
            rest.is_empty() || rest.starts_with('#')
        })
}

/// A YAML value as the spec sees it.
#[derive(Debug)]
enum RawNode {
    Text(String),
    Bool(bool),
    Map(IndexMap<Spanned<String>, Spanned<RawNode>>),
    Other,
}

impl<'de> serde::Deserialize<'de> for RawNode {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        deserializer.deserialize_any(RawVisitor)
    }
}

struct RawVisitor;

impl<'de> Visitor<'de> for RawVisitor {
    type Value = RawNode;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a string, a boolean or a map")
    }
    fn visit_str<E: de::Error>(self, v: &str) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Text(v.to_string()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Text(v))
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, _: i64) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Other)
    }
    fn visit_u64<E: de::Error>(self, _: u64) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Other)
    }
    fn visit_f64<E: de::Error>(self, _: f64) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Other)
    }
    fn visit_unit<E: de::Error>(self) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Other)
    }
    fn visit_none<E: de::Error>(self) -> std::result::Result<RawNode, E> {
        Ok(RawNode::Other)
    }
    fn visit_seq<A: de::SeqAccess<'de>>(
        self,
        mut seq: A,
    ) -> std::result::Result<RawNode, A::Error> {
        while seq.next_element::<de::IgnoredAny>()?.is_some() {}
        Ok(RawNode::Other)
    }
    fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> std::result::Result<RawNode, A::Error> {
        let mut map = IndexMap::new();
        while let Some(key) = access.next_key::<Spanned<String>>()? {
            let value = access.next_value::<Spanned<RawNode>>()?;
            map.insert(key, value);
        }
        Ok(RawNode::Map(map))
    }
}

fn parse(text: &str, at: &str) -> Result<RawNode> {
    use crate::fsutil::YamlError;
    crate::fsutil::from_yaml::<RawNode>(text).map_err(|e| {
        let line = e.line();
        let message = e.message("a spec file");
        let message = match e {
            YamlError::SeveralDocuments { .. } => message,
            YamlError::TooDeep { .. } => {
                format!("{message}; flatten it, or move child oughts into a directory of their own")
            }
            YamlError::TooLarge { .. } => format!("{message}; split it into smaller files"),
            // An unquoted `: ` in an intent, or one starting with a backtick: common in prose.
            YamlError::Invalid(_)
                if message == "mapping values are not allowed in this context"
                    || message.starts_with("unexpected character: ``") =>
            {
                format!(
                    "invalid YAML: {message}; a text value with `: ` or starting with a backtick needs quotes, or `>` and the text on the lines below"
                )
            }
            YamlError::Invalid(_) => format!("invalid YAML: {message}"),
        };
        Error::SpecYaml {
            at: if line > 0 {
                format!("{at}:{line}")
            } else {
                at.to_string()
            },
            message,
        }
    })
}
