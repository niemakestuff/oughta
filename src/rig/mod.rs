//! Rigs: `rig.star` loaded, typechecked and run in the embedded Starlark interpreter
//! (sections 3.2.1, 4.1–4.3).

pub mod builder;
pub mod context;
pub mod csv;
pub mod fixture;
pub mod outside_tests;
pub mod types;
pub mod verdict;
pub mod yaml;

use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use starlark::docs::{DocFunction, DocItem, DocMember};
use starlark::environment::{FrozenModule, Globals, GlobalsBuilder, LibraryExtension, Module};
use starlark::eval::{BeforeStmtFunc, BeforeStmtFuncDyn, Evaluator, FileLoader};
use starlark::syntax::ast::{AstStmt, ParameterP, StmtP};
use starlark::syntax::{AstModule, Dialect, DialectTypes};
use starlark::typing::Ty;
use starlark::values::list::ListRef;
use starlark::values::tuple::TupleRef;
use starlark::values::{OwnedFrozenValue, Value, ValueLike};

use crate::command::CappedBuffer;
use crate::drift::Workspace;
use crate::rig::builder::{RigNamespace, RigValue};
use crate::rig::context::{
    ContextRole, Ctx, CtxInner, LoadedRigs, PreviousData, ReadingEnv, StoreSlot,
};
use crate::rig::verdict::{StarVerdict, TY_VERDICT, VerdictNamespace};
use crate::spec::Checked;
use crate::verdict::VerdictKind;

pub const CUE_TIMEOUT: Duration = Duration::from_secs(1);
pub const DRILL_TIMEOUT: Duration = Duration::from_secs(5);

/// The parameter oughta passes the context in.
pub const CONTEXT_PARAMETER: &str = "ctx";
/// The parameter oughta passes a drill case's input in.
pub const DRILL_INPUT_PARAMETER: &str = "param";

/// Set on Ctrl-C: every running rig stops at its next statement (G8).
pub static INTERRUPTED: AtomicBool = AtomicBool::new(false);

/// How long a rig may keep running past its deadline (or past Ctrl-C) before oughta stops: work
/// that runs no statement (typechecking, one long built-in call) never sees the deadline.
pub const STUCK_GRACE: Duration = Duration::from_secs(5);

/// What runs Starlark code past a deadline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stuck {
    /// The rig of this ought.
    Rig(String),
    /// The creating function of a shared fixture: `NAME` in FILE.
    SharedFixture(String),
}

/// What stopped the command: something stuck past its deadline, or Ctrl-C that a stuck rig
/// didn't answer (`None`). Set once by the watchdog; `main` waits for it.
pub static STUCK: OnceLock<Option<Stuck>> = OnceLock::new();

/// The thread to wake when `STUCK` is set.
pub static WAITING: OnceLock<std::thread::Thread> = OnceLock::new();

/// The rigs and fixtures being loaded or run now: an id, what it is, the session's deadline.
type Watched = Vec<(u64, Stuck, Arc<Mutex<Instant>>)>;
static WATCHED: Mutex<Watched> = Mutex::new(Vec::new());

/// Watches a rig while it's loaded and run; dropping it ends the watch.
struct Watch(u64);

impl Watch {
    fn start(what: Stuck, deadline: Arc<Mutex<Instant>>) -> Watch {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        static WATCHDOG: Mutex<bool> = Mutex::new(false);
        start_watchdog(&mut WATCHDOG.lock().unwrap(), WATCHDOG_STACK, watchdog);
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        WATCHED.lock().unwrap().push((id, what, deadline));
        Watch(id)
    }
}

/// The watchdog's stack: the size threads get by default.
const WATCHDOG_STACK: usize = 2 * 1024 * 1024;

/// Starts `watchdog` on a thread of `stack` bytes unless `started`, and records whether it did:
/// refused a thread, it's started with a later watch instead, and the run goes on.
pub(crate) fn start_watchdog(started: &mut bool, stack: usize, watchdog: fn()) {
    if !*started {
        *started = std::thread::Builder::new()
            .stack_size(stack)
            .spawn(watchdog)
            .is_ok();
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        WATCHED.lock().unwrap().retain(|(id, _, _)| *id != self.0);
    }
}

/// Stops the command when a watched rig runs `STUCK_GRACE` past its deadline, or past Ctrl-C:
/// kills the processes rigs started and wakes `main`, which ends the process.
fn watchdog() {
    let mut interrupted_at = None;
    loop {
        std::thread::sleep(Duration::from_millis(100));
        let now = Instant::now();
        if INTERRUPTED.load(Ordering::Relaxed) {
            interrupted_at.get_or_insert(now);
        }
        let stuck = WATCHED
            .lock()
            .unwrap()
            .iter()
            .find_map(|(_, name, deadline)| {
                let limit = *deadline.lock().unwrap();
                let limit = interrupted_at.map_or(limit, |at: Instant| limit.min(at));
                (now >= limit + STUCK_GRACE).then(|| name.clone())
            });
        if let Some(name) = stuck {
            crate::runner::tracker().kill_all();
            let _ = STUCK.set(interrupted_at.is_none().then_some(name));
            if let Some(main) = WAITING.get() {
                main.unpark();
            }
            return;
        }
    }
}

/// An error raised inside Starlark by oughta's own types.
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct RigError(pub String);

pub fn rig_error(message: &str) -> starlark::Error {
    starlark::Error::new_other(RigError(message.to_string()))
}

/// Standard Starlark plus type annotations: no lambdas (they can't be annotated), no
/// f-strings, no top-level `if`/`for`.
const DIALECT: Dialect = Dialect {
    enable_types: DialectTypes::Enable,
    enable_lambda: false,
    enable_keyword_only_arguments: true,
    ..Dialect::Standard
};

static GLOBALS: LazyLock<Globals> = LazyLock::new(|| {
    let mut g = GlobalsBuilder::extended_by(&[
        LibraryExtension::RecordType,
        LibraryExtension::Json,
        LibraryExtension::Typing,
        LibraryExtension::Print,
    ]);
    yaml::register(&mut g);
    csv::register(&mut g);
    g.set("Verdict", VerdictNamespace);
    g.set("Rig", RigNamespace);
    g.set("SharedFixture", fixture::SharedFixtureNamespace);
    for role in context::ContextRole::ALL {
        g.set(role.type_name(), context::ContextNamespace(role));
    }
    for t in context::type_names() {
        let name = t.name;
        g.set(name, t);
    }
    g.build()
});

/// Why a rig function didn't give a usable result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    Timeout,
    /// Stopped by the fixed limit of a drill, before the rig's own limit.
    DrillTimeout,
    Interrupted,
    MissingEnvironmentVariable(String),
    Starlark(String),
}

impl Failure {
    pub fn message(&self) -> String {
        match self {
            Failure::Timeout => "timeout".into(),
            Failure::DrillTimeout => "drill timeout".into(),
            Failure::Interrupted => "interrupted".into(),
            Failure::MissingEnvironmentVariable(v) => {
                format!("environment variable {v} is not set")
            }
            Failure::Starlark(m) => m.clone(),
        }
    }
}

fn starlark_message(e: &starlark::Error) -> String {
    let message = e.without_diagnostic().to_string();
    let mut message = message.trim().to_string();
    // Starlark's own wording would have the rig writer enable them, which a rig can't.
    if message == "Your Starlark dialect must enable f-strings to use them" {
        message = "f-strings aren't available in rigs; use `%` or `.format()`".into();
    }
    // Starlark's wording says what's missing, not the way around it.
    if message == "`tuple[]` is implemented only for `tuple[T, ...]`" {
        message.push_str("; write a fixed-length tuple type as `(str, int)`, or use a record");
    } else if message.starts_with("Unsupported format character") {
        message.push_str("; `%` takes no width or precision: build the text yourself");
    }
    // In an annotation, Starlark refuses a store type that isn't a type before `at` sees it.
    if let Some(span) = e.span()
        && (message.ends_with(" expression is not allowed in type expression")
            || message.ends_with("is not a valid type annotation"))
        && let Some(role) = context_subscript_of(span)
    {
        message = format!(
            "{role}[...] takes the store's type, not `{}`",
            span.source_span()
        );
    }
    match e.span() {
        Some(span) => format!(
            "{}:{}: {message}",
            span.filename(),
            span.resolve_span().begin.line + 1
        ),
        None => message.to_string(),
    }
}

/// The context type, such as `ProbeContext`, whose subscript is all of `span`: `ProbeContext[X]`
/// with `span` covering `X`.
fn context_subscript_of(span: &starlark::codemap::FileSpan) -> Option<&'static str> {
    let source = span.file.source();
    let before = source.get(..span.span.begin().get() as usize)?.trim_end();
    let after = source.get(span.span.end().get() as usize..)?.trim_start();
    if !after.starts_with(']') {
        return None;
    }
    let before = before.strip_suffix('[')?.trim_end();
    ContextRole::ALL
        .into_iter()
        .map(ContextRole::type_name)
        .find(|name| {
            before.strip_suffix(name).is_some_and(|rest| {
                !rest
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_alphanumeric() || c == '_' || c == '.')
            })
        })
}

// ---- loading ----

/// The deepest a Starlark file may nest. The parser and evaluator recurse once per level, so a
/// deeper file could overflow the stack; it's refused before parsing instead.
const MAX_NESTING: usize = 100;

/// The longest chain of operators, calls, attribute reads and `elif`s along one path through a
/// file. The parser recurses once per link too, so a longer one is refused the same way.
const MAX_CHAIN: usize = 1000;

/// Which limit a file goes over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Deep {
    /// Open brackets plus indentation levels, over `MAX_NESTING`.
    Nesting,
    /// Links in a chain, over `MAX_CHAIN`.
    Chain,
}

/// The first line (1-based) where `text` goes over a limit, outside strings and comments: open
/// brackets plus indentation levels over `MAX_NESTING`, or links over `MAX_CHAIN`. A link is an
/// operator, keyword operator, `.` or open bracket in one expression, counting those of the
/// enclosing expressions, or an `elif` of an `if` it's in.
fn too_deep(text: &str) -> Option<(usize, Deep)> {
    let bytes = text.as_bytes();
    // Open indentation levels: width and `elif`s in a row, from column 0.
    let mut levels: Vec<(usize, usize)> = vec![(0, 0)];
    // Links in the expression outside brackets, then inside each open bracket.
    let mut chain: Vec<usize> = vec![0];
    let mut line = 1;
    let mut line_start = true;
    let mut i = 0;
    let word = |at: usize| -> &[u8] {
        let len = bytes[at..]
            .iter()
            .take_while(|b| b.is_ascii_alphanumeric() || **b == b'_')
            .count();
        &bytes[at..at + len]
    };
    while i < bytes.len() {
        let brackets = chain.len() - 1;
        if line_start {
            line_start = false;
            if brackets == 0 {
                let mut j = i;
                while j < bytes.len() && (bytes[j] == b' ' || bytes[j] == b'\t') {
                    j += 1;
                }
                let width = j - i;
                // Blank and comment-only lines don't change the indentation.
                if j < bytes.len() && bytes[j] != b'\n' && bytes[j] != b'#' {
                    while levels.len() > 1 && levels.last().is_some_and(|&(w, _)| w > width) {
                        levels.pop();
                    }
                    if width > levels.last().map_or(0, |&(w, _)| w) {
                        levels.push((width, 0));
                    }
                    if levels.len() - 1 > MAX_NESTING {
                        return Some((line, Deep::Nesting));
                    }
                    let elifs = &mut levels.last_mut().expect("column 0").1;
                    match word(j) {
                        b"elif" => *elifs += 1,
                        b"else" => {}
                        _ => *elifs = 0,
                    }
                    if levels.iter().map(|&(_, e)| e).sum::<usize>() > MAX_CHAIN {
                        return Some((line, Deep::Chain));
                    }
                }
                i = j;
                continue;
            }
        }
        let mut link = false;
        match bytes[i] {
            b'\n' => {
                line += 1;
                line_start = true;
                if brackets == 0 {
                    chain[0] = 0;
                }
            }
            b'#' => {
                while i + 1 < bytes.len() && bytes[i + 1] != b'\n' {
                    i += 1;
                }
            }
            b'(' | b'[' | b'{' => {
                link = true;
                chain.push(0);
                if levels.len() - 1 + brackets + 1 > MAX_NESTING {
                    return Some((line, Deep::Nesting));
                }
            }
            b')' | b']' | b'}' => {
                if chain.len() > 1 {
                    chain.pop();
                }
            }
            b',' | b';' | b':' => *chain.last_mut().expect("outside brackets") = 0,
            b'.' => link = true,
            b'+' | b'-' | b'*' | b'/' | b'%' | b'&' | b'|' | b'^' | b'~' | b'<' | b'>' | b'!'
            | b'=' => {
                let op = bytes[i..]
                    .iter()
                    .take_while(|b| b"+-*/%&|^~<>!=".contains(b))
                    .count();
                let assigns = bytes[i + op - 1] == b'='
                    && !matches!(&bytes[i..i + op], b"==" | b"<=" | b">=" | b"!=");
                if assigns {
                    *chain.last_mut().expect("outside brackets") = 0;
                } else {
                    link = true;
                }
                i += op - 1;
            }
            b'0'..=b'9' => {
                // A number, with any `.` or exponent sign in it.
                while i + 1 < bytes.len()
                    && (bytes[i + 1].is_ascii_alphanumeric()
                        || bytes[i + 1] == b'.'
                        || bytes[i + 1] == b'_'
                        || (matches!(bytes[i + 1], b'+' | b'-') && matches!(bytes[i], b'e' | b'E')))
                {
                    i += 1;
                }
            }
            b'a'..=b'z' | b'A'..=b'Z' | b'_' => {
                let w = word(i);
                link = matches!(
                    w,
                    b"and" | b"or" | b"not" | b"in" | b"is" | b"if" | b"else" | b"for"
                );
                i += w.len() - 1;
            }
            quote @ (b'"' | b'\'') => {
                let triple = bytes.get(i + 1) == Some(&quote) && bytes.get(i + 2) == Some(&quote);
                i += if triple { 3 } else { 1 };
                while i < bytes.len() {
                    match bytes[i] {
                        b'\\' => {
                            i += 1;
                            if bytes.get(i) == Some(&b'\n') {
                                line += 1;
                            }
                        }
                        b'\n' if !triple => break,
                        b'\n' => line += 1,
                        c if c == quote
                            && (!triple
                                || (bytes.get(i + 1) == Some(&quote)
                                    && bytes.get(i + 2) == Some(&quote))) =>
                        {
                            if triple {
                                i += 2;
                            }
                            break;
                        }
                        _ => {}
                    }
                    i += 1;
                }
                // An unterminated one-line string: the newline is handled next.
                if i < bytes.len() && bytes[i] == b'\n' {
                    continue;
                }
            }
            _ => {}
        }
        if link {
            // An open bracket's link belongs to the expression around it.
            let at = chain.len()
                - if bytes[i] == b'(' || bytes[i] == b'[' || bytes[i] == b'{' {
                    2
                } else {
                    1
                };
            chain[at] += 1;
            let links: usize =
                chain.iter().sum::<usize>() + levels.iter().map(|&(_, e)| e).sum::<usize>();
            if links > MAX_CHAIN {
                return Some((line, Deep::Chain));
            }
        }
        i += 1;
    }
    None
}

#[derive(Clone)]
enum Base {
    /// Relative loads start from this rig's folder.
    Rig(String),
    /// Relative loads start from `.oughta/shared/`.
    Shared,
}

/// Captures `print()` output, capped.
#[derive(Default, Clone)]
pub struct Printed(Arc<Mutex<CappedBuffer>>);

impl Printed {
    pub fn take(&self) -> String {
        std::mem::take(&mut *self.0.lock().unwrap()).into_string()
    }
}

impl starlark::PrintHandler for Printed {
    fn println(&self, text: &str) -> starlark::Result<()> {
        let mut b = self.0.lock().unwrap();
        b.push(text.as_bytes());
        b.push(b"\n");
        Ok(())
    }
}

/// Where each `def` of each evaluated file starts and ends (byte offsets), by file name.
type Defs = Arc<Mutex<HashMap<String, Vec<(u32, u32)>>>>;

/// Stops evaluation at the next statement once the deadline passes or on Ctrl-C, and on
/// recursion, which Starlark forbids.
struct DeadlineHook {
    deadline: Arc<Mutex<Instant>>,
    defs: Defs,
    /// The call stack's depth and top call site when it was last checked for recursion.
    checked: Option<(usize, Option<starlark::codemap::FileSpan>)>,
}

impl<'e> BeforeStmtFuncDyn<'e> for DeadlineHook {
    fn call<'v>(
        &mut self,
        span: starlark::codemap::FileSpanRef,
        _continued: bool,
        eval: &mut Evaluator<'v, '_, 'e>,
    ) -> starlark::Result<()> {
        if INTERRUPTED.load(Ordering::Relaxed) {
            return Err(rig_error("interrupted"));
        }
        if Instant::now() >= *self.deadline.lock().unwrap() {
            return Err(rig_error("timeout"));
        }
        // Only a newly entered function can make a recursive call stack.
        let top = (eval.call_stack_count(), eval.call_stack_top_location());
        if self.checked.as_ref() != Some(&top) {
            self.checked = Some(top);
            if let Some(name) = recursive_function(span, eval, &self.defs) {
                return Err(rig_error(&format!(
                    "`{name}` calls itself; Starlark has no recursion, so use a `for` loop over a finite range"
                )));
            }
        }
        Ok(())
    }
}

/// The name of a function that appears twice on the call stack, if any. A frame's location
/// is its call site in the caller, so where a function is running is the next frame's location
/// (or `current` for the top frame); the innermost `def` around it is the function.
fn recursive_function(
    current: starlark::codemap::FileSpanRef,
    eval: &Evaluator,
    defs: &Defs,
) -> Option<String> {
    let frames = eval.call_stack().frames;
    let defs = defs.lock().unwrap();
    let mut seen = BTreeSet::new();
    for (n, frame) in frames.iter().enumerate() {
        let (file, at) = match frames.get(n + 1) {
            Some(next) => match &next.location {
                Some(l) => (l.filename().to_string(), l.span.begin().get()),
                None => continue,
            },
            None => (current.filename().to_string(), current.span.begin().get()),
        };
        let def = defs.get(&file).and_then(|d| {
            d.iter()
                .filter(|(begin, end)| *begin <= at && at < *end)
                .max_by_key(|(begin, _)| *begin)
                .copied()
        });
        if let Some(def) = def
            && !seen.insert((file, def))
        {
            return Some(frame.name.clone());
        }
    }
    None
}

/// One load of a rig and everything it loads, sharing modules so each file is evaluated once.
struct Session<'a> {
    ws: &'a Workspace,
    modules: RefCell<HashMap<PathBuf, FrozenModule>>,
    loading: RefCell<Vec<PathBuf>>,
    loaded_rigs: RefCell<BTreeSet<String>>,
    deadline: Arc<Mutex<Instant>>,
    defs: Defs,
    printed: Printed,
}

struct Loader<'s, 'a> {
    session: &'s Session<'a>,
    base: Base,
}

impl FileLoader for Loader<'_, '_> {
    fn load(&self, path: &str) -> starlark::Result<FrozenModule> {
        self.session
            .load(path, &self.base)
            .map_err(|e| rig_error(&e))
    }
}

fn instrument(eval: &mut Evaluator, session: &Session) {
    eval.before_stmt_for_dap(BeforeStmtFunc::from_dyn(Box::new(DeadlineHook {
        deadline: session.deadline.clone(),
        defs: session.defs.clone(),
        checked: None,
    })));
}

fn safe_relative(path: &str) -> bool {
    let p = Path::new(path);
    !path.is_empty()
        && !path.contains('\\')
        && !p.is_absolute()
        // A leading `./` is relative too: `./lib.star` is `lib.star`.
        && p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

impl<'a> Session<'a> {
    fn new(ws: &'a Workspace, deadline: Instant) -> Session<'a> {
        Session {
            ws,
            modules: RefCell::new(HashMap::new()),
            loading: RefCell::new(Vec::new()),
            loaded_rigs: RefCell::new(BTreeSet::new()),
            deadline: Arc::new(Mutex::new(deadline)),
            defs: Defs::default(),
            printed: Printed::default(),
        }
    }

    fn resolve(&self, path: &str, base: &Base) -> Result<(PathBuf, Base), String> {
        let project = &self.ws.project;
        if let Some(name) = path.strip_prefix("rig:") {
            let concrete = self.ws.spec.get(name).is_some_and(|o| o.is_concrete());
            if !concrete {
                return Err(format!(
                    "load(\"{path}\"): `{name}` is not a concrete ought in the spec"
                ));
            }
            self.loaded_rigs.borrow_mut().insert(name.to_string());
            return Ok((
                project.rig_dir(name).join("rig.star"),
                Base::Rig(name.to_string()),
            ));
        }
        let (rel, base) = match path.strip_prefix("shared:") {
            Some(rel) => (rel, Base::Shared),
            None => (path, base.clone()),
        };
        if !safe_relative(rel) {
            return Err(format!(
                "load(\"{path}\"): paths are relative to the rig folder (or shared:), without `..` or absolute paths"
            ));
        }
        let dir = match &base {
            Base::Rig(name) => project.rig_dir(name),
            Base::Shared => project.shared_dir(),
        };
        let rel: PathBuf = Path::new(rel)
            .components()
            .filter(|c| matches!(c, Component::Normal(_)))
            .collect();
        Ok((dir.join(rel), base))
    }

    fn load(&self, path: &str, base: &Base) -> Result<FrozenModule, String> {
        let (file, base) = self.resolve(path, base)?;
        if let Some(m) = self.modules.borrow().get(&file) {
            return Ok(m.clone());
        }
        if self.loading.borrow().contains(&file) {
            return Err(format!("load loop: `{path}` is already being loaded"));
        }
        self.loading.borrow_mut().push(file.clone());
        let result = self.eval_file(&file, base);
        self.loading.borrow_mut().pop();
        let module = result?;
        self.modules.borrow_mut().insert(file, module.clone());
        Ok(module)
    }

    fn eval_file(&self, file: &Path, base: Base) -> Result<FrozenModule, String> {
        let shown = crate::project::slash_relative(file, &self.ws.project.root);
        if let Some(actual) = not_on_disk(file, &self.ws.project.dot_dir()) {
            return Err(match actual {
                Some(actual) => format!(
                    "{shown} doesn't exist; {} does, and names must match exactly on every platform",
                    crate::project::slash_relative(&actual, &self.ws.project.root)
                ),
                None => format!("{shown} doesn't exist"),
            });
        }
        if !file.is_file() {
            return Err(format!("{shown} doesn't exist"));
        }
        if self.ws.ignores.is_ignored(file, false) {
            return Err(format!(
                "{shown} is matched by a .gitignore, so it's outside the hashed set"
            ));
        }
        let text = std::fs::read_to_string(file).map_err(|e| format!("{shown}: {e}"))?;
        // A byte order mark, as some Windows tools write, isn't part of the code.
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let text = text.replace("\r\n", "\n");
        match too_deep(&text) {
            Some((line, Deep::Nesting)) => {
                return Err(format!(
                    "{shown}:{line}: nested more than {MAX_NESTING} levels deep (open brackets and indentation together); flatten it with helper functions or variables"
                ));
            }
            Some((line, Deep::Chain)) => {
                return Err(format!(
                    "{shown}:{line}: chains more than {MAX_CHAIN} operators, calls, attribute reads or elifs; split it with helper functions or variables"
                ));
            }
            None => {}
        }
        let ast = AstModule::parse(&shown, text, &DIALECT).map_err(|e| starlark_message(&e))?;
        check_annotations(&ast, &shown)?;
        let mut defs = Vec::new();
        walk_defs(ast.statement(), &mut |stmt| {
            if let StmtP::Def(_) = &stmt.node {
                defs.push((stmt.span.begin().get(), stmt.span.end().get()));
            }
        });
        self.defs.lock().unwrap().insert(shown.clone(), defs);
        let loader = Loader {
            session: self,
            base,
        };
        Module::with_temp_heap(|module| {
            {
                let mut eval = Evaluator::new(&module);
                eval.set_loader(&loader);
                eval.enable_static_typechecking(true);
                eval.set_print_handler(&self.printed);
                instrument(&mut eval, self);
                eval.eval_module(ast, &GLOBALS)
                    .map_err(|e| starlark_message(&e))?;
            }
            module.freeze().map_err(|e| format!("{shown}: {e:?}"))
        })
    }
}

/// Whether `file` under `from` isn't named exactly so on disk, though the file system may
/// ignore letter case or trailing dots: `Some(Some(path))` when `path` matches it but for
/// letter case, `Some(None)` when nothing does.
fn not_on_disk(file: &Path, from: &Path) -> Option<Option<PathBuf>> {
    let rel = file.strip_prefix(from).ok()?;
    let mut actual = from.to_path_buf();
    let mut miscased = false;
    for part in rel.components() {
        let part = part.as_os_str();
        let names: Vec<_> = std::fs::read_dir(&actual)
            .map(|entries| entries.flatten().map(|e| e.file_name()).collect())
            .unwrap_or_default();
        if names.iter().any(|n| n == part) {
            actual.push(part);
            continue;
        }
        let lower = part.to_string_lossy().to_lowercase();
        let Some(name) = names
            .iter()
            .find(|n| n.to_string_lossy().to_lowercase() == lower)
        else {
            return Some(None);
        };
        actual.push(name);
        miscased = true;
    }
    miscased.then_some(Some(actual))
}

/// Every function must annotate all its parameters and its return type.
fn check_annotations(ast: &AstModule, shown: &str) -> Result<(), String> {
    let mut problem = None;
    walk_defs(ast.statement(), &mut |stmt| {
        if problem.is_some() {
            return;
        }
        let StmtP::Def(def) = &stmt.node else {
            return;
        };
        let line = ast.file_span(stmt.span).resolve_span().begin.line + 1;
        let name = &def.name.node.ident;
        for p in &def.params {
            let (ident, ty) = match &p.node {
                ParameterP::Normal(i, t, _) | ParameterP::Args(i, t) | ParameterP::KwArgs(i, t) => {
                    (i, t)
                }
                _ => continue,
            };
            if ty.is_none() {
                let p = &ident.node.ident;
                let example = match p.as_str() {
                    // The AST doesn't say yet whether the function is a cue, a probe or a helper.
                    CONTEXT_PARAMETER => "ctx: ProbeContext` in a probe, `ctx: CueContext` in a cue, `ctx: Context` in a helper".to_string(),
                    DRILL_INPUT_PARAMETER => "param: int".to_string(),
                    _ => format!("{p}: str"),
                };
                problem = Some(format!(
                    "{shown}:{line}: parameter `{p}` of `{name}` has no type annotation; types are required, as in `{example}`"
                ));
                return;
            }
        }
        if def.return_type.is_none() {
            problem = Some(format!(
                "{shown}:{line}: `{name}` has no return type; types are required, as in `def {name}(...) -> Verdict:`"
            ));
        }
    });
    problem.map_or(Ok(()), Err)
}

fn walk_defs(stmt: &AstStmt, f: &mut dyn FnMut(&AstStmt)) {
    f(stmt);
    stmt.visit_stmt(|s| walk_defs(s, f));
}

// ---- the rig's functions ----

/// What a parameter of a function oughta calls receives.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ParamRole {
    Ctx(Option<Ty>),
    DrillInput(Ty),
    Env { name: String, required: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Role {
    Cue,
    Probe,
    DrillProbe,
}

impl Role {
    /// The context its `ctx` parameter is typed with.
    fn context_role(self) -> context::ContextRole {
        match self {
            Role::Cue => context::ContextRole::Cue,
            Role::Probe | Role::DrillProbe => context::ContextRole::Probe,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Role::Cue => "cue",
            Role::Probe => "probe",
            Role::DrillProbe => "drill probe",
        }
    }
}

fn is_env_name(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && name
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// The parameters of a function oughta calls, checked against its role.
fn signature(f: Value, role: Role) -> Result<Vec<(String, ParamRole)>, String> {
    let DocItem::Member(DocMember::Function(doc)) = f.documentation() else {
        return Err(format!(
            "the {} `{f}` is not a function defined with def",
            role.name()
        ));
    };
    // A def shows as `FILE.NAME`; its name alone reads better.
    let shown = f.to_string();
    let f = shown
        .rsplit_once('.')
        .map_or(shown.as_str(), |(_, name)| name);
    check_return(&doc, role, f)?;
    let DocFunction { params, .. } = doc;
    if params.args.is_some() || params.kwargs.is_some() {
        return Err(format!(
            "the {} `{f}` can't take *args or **kwargs",
            role.name()
        ));
    }
    let mut out = Vec::new();
    let mut has_param = false;
    for p in params.regular_params() {
        let role_of = if p.name == CONTEXT_PARAMETER {
            let wanted = role.context_role();
            match context::context_of_param(&p.typ) {
                Some((r, t)) if r == wanted => ParamRole::Ctx(t),
                // Another role's context, or a helper's: the same store type in the right one.
                Some((_, t)) => {
                    return Err(format!(
                        "parameter `ctx` of the {} `{f}` must be typed {}, not {}",
                        role.name(),
                        wanted.shown(t.as_ref()),
                        p.typ
                    ));
                }
                None => {
                    return Err(format!(
                        "parameter `ctx` of the {} `{f}` must be typed {n} or {n}[T], not {}",
                        role.name(),
                        p.typ,
                        n = wanted.type_name()
                    ));
                }
            }
        } else if p.name == DRILL_INPUT_PARAMETER && role == Role::DrillProbe {
            has_param = true;
            ParamRole::DrillInput(p.typ.clone())
        } else if is_env_name(&p.name) {
            if p.typ != Ty::string() {
                return Err(format!(
                    "parameter `{}` of `{f}` is an environment variable, so it must be typed str",
                    p.name
                ));
            }
            ParamRole::Env {
                name: p.name.clone(),
                required: p.default_value.is_none(),
            }
        } else {
            return Err(format!(
                "parameter `{}` of the {} `{f}` matches nothing: oughta passes only `ctx`{} UPPERCASE environment variables",
                p.name,
                role.name(),
                if role == Role::DrillProbe {
                    ", `param` and"
                } else {
                    " and"
                }
            ));
        };
        out.push((p.name.clone(), role_of));
    }
    if role == Role::DrillProbe && !has_param {
        return Err(format!(
            "the drill probe `{f}` needs a parameter named `param` for each case's input"
        ));
    }
    Ok(out)
}

fn check_return(doc: &DocFunction, role: Role, f: &str) -> Result<(), String> {
    let (expected, shown) = match role {
        Role::Cue => (Ty::bool(), "bool"),
        Role::Probe | Role::DrillProbe => (TY_VERDICT.clone(), "Verdict"),
    };
    if doc.ret.typ != expected {
        return Err(format!(
            "the {} `{f}` must be declared `-> {shown}`, not `-> {}`",
            role.name(),
            doc.ret.typ
        ));
    }
    Ok(())
}

/// The store type all store-using functions of the rig agree on.
fn store_type(sigs: &[&[(String, ParamRole)]]) -> Result<Option<Ty>, String> {
    let mut found: Option<Ty> = None;
    for sig in sigs {
        for (_, role) in sig.iter() {
            if let ParamRole::Ctx(Some(t)) = role {
                match &found {
                    Some(f) if f != t => {
                        return Err(format!(
                            "functions of this rig declare different store types: Context[{f}] and Context[{t}]; use one"
                        ));
                    }
                    _ => found = Some(t.clone()),
                }
            }
        }
    }
    Ok(found)
}

/// A drill case: its input, the kind it expects, and the text the reason must contain, if any.
struct Case<'v> {
    input: Value<'v>,
    expected: VerdictKind,
    expected_reason_contains: Option<String>,
}

/// The drill probe, its signature and its cases.
type DrillParts<'v> = (Value<'v>, Vec<(String, ParamRole)>, Vec<Case<'v>>);

/// The rig as `main()` built it, with each function's signature checked.
struct Built<'v> {
    cue: Option<(Value<'v>, Vec<(String, ParamRole)>)>,
    probe: (Value<'v>, Vec<(String, ParamRole)>),
    probe_timeout: Duration,
    drill: Option<DrillParts<'v>>,
    store_ty: Option<Ty>,
}

fn call_main<'v>(
    module: &FrozenModule,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Result<Value<'v>, String> {
    let Ok(main) = module.get("main") else {
        return Err("rig.star has no main(); it must return the rig: `def main() -> Rig:`".into());
    };
    let main = context::frozen_in(&main, eval);
    let rig = eval
        .eval_function(main, &[], &[])
        .map_err(|e| format!("main(): {}", starlark_message(&e)))?;
    if RigValue::from_value(rig).is_none() {
        return Err(format!("main() must return a Rig, not `{rig}`"));
    }
    Ok(rig)
}

/// The store type of a loaded rig, as its `main()` declares it: the `T` of the contexts its
/// cue, probe and drill probe take.
fn store_type_of_loaded<'v>(
    module: &FrozenModule,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Result<Option<Ty>, String> {
    let rig = call_main(module, eval)?;
    let r = RigValue::from_value(rig).expect("checked");
    let mut sigs = Vec::new();
    for (f, role) in [
        (r.cue, Role::Cue),
        (r.probe, Role::Probe),
        (r.drill_probe, Role::DrillProbe),
    ] {
        if !f.is_none() {
            sigs.push(signature(f, role)?);
        }
    }
    store_type(&sigs.iter().map(Vec::as_slice).collect::<Vec<_>>())
}

fn build<'v>(
    rig: Value<'v>,
    checked: &Checked,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Result<Built<'v>, String> {
    let r = RigValue::from_value(rig).expect("checked");
    let set = |v: Value<'v>| (!v.is_none()).then_some(v);
    let Some(probe) = set(r.probe) else {
        return Err("the rig has no probe: add .probe(function) in main()".into());
    };
    let cue = match (set(r.cue), checked) {
        (Some(_), Checked::Always) => {
            return Err(
                "the rig has a cue, but its ought is `checked: always`: remove .cue(...)".into(),
            );
        }
        (None, Checked::Prose(_)) => {
            return Err(
                "the rig has no cue, but its ought isn't `checked: always`: add .cue(function)"
                    .into(),
            );
        }
        (c, _) => c,
    };
    let cue = cue
        .map(|c| signature(c, Role::Cue).map(|s| (c, s)))
        .transpose()?;
    let probe_sig = signature(probe, Role::Probe)?;
    // A `.drill_probe` call is always checked, even with `None` for its function or cases, so
    // a rig can't skip its drill gate.
    let drill = match (set(r.drill_probe), set(r.drill_cases)) {
        (None, None) => None,
        _ => {
            let f = r.drill_probe;
            let sig = signature(f, Role::DrillProbe)?;
            let cases = drill_cases(&sig, r.drill_cases, eval)?;
            Some((f, sig, cases))
        }
    };
    let mut sigs: Vec<&[(String, ParamRole)]> = vec![&probe_sig];
    if let Some((_, s)) = &cue {
        sigs.push(s);
    }
    if let Some((_, s, _)) = &drill {
        sigs.push(s);
    }
    let store_ty = store_type(&sigs)?;
    Ok(Built {
        cue,
        probe: (probe, probe_sig),
        probe_timeout: Duration::from_millis(r.probe_timeout_in_ms),
        drill,
        store_ty,
    })
}

fn drill_cases<'v>(
    sig: &[(String, ParamRole)],
    cases: Value<'v>,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Result<Vec<Case<'v>>, String> {
    let param_ty = sig
        .iter()
        .find_map(|(_, r)| match r {
            ParamRole::DrillInput(t) => Some(t.clone()),
            _ => None,
        })
        .expect("checked");
    let Some(list) = ListRef::from_value(cases) else {
        return Err("drill_probe cases must be a list of (input, expected) pairs".into());
    };
    let mut out = Vec::new();
    for (n, case) in list.iter().enumerate() {
        let n = n + 1;
        let pair = TupleRef::from_value(case)
            .filter(|t| t.len() == 2)
            .ok_or_else(|| {
                format!("drill case {n} must be an (input, expected) pair, not `{case}`")
            })?;
        let (input, expected) = (pair.content()[0], pair.content()[1]);
        // Only Fail and Unknown can be called, so a called verdict is one of them, with a text.
        let (kind, expected_reason_contains) = expected
            .downcast_ref::<StarVerdict>()
            .filter(|v| v.kind != VerdictKind::Error)
            .map(|v| (v.kind, v.reason.clone()))
            .ok_or_else(|| {
                format!(
                    "drill case {n}: expected must be Verdict.Pass, Verdict.Fail, Verdict.Unknown, Verdict.Fail(\"text\") or Verdict.Unknown(\"text\"), not `{expected}`"
                )
            })?;
        if !types::matches(&param_ty, input, eval.heap()) {
            return Err(format!(
                "drill case {n}: input `{input}` doesn't match param's type {param_ty}"
            ));
        }
        out.push(Case {
            input,
            expected: kind,
            expected_reason_contains,
        });
    }
    let has = |k| out.iter().any(|c| c.expected == k);
    if !has(VerdictKind::Pass) || !has(VerdictKind::Fail) {
        return Err(
            "drill cases need at least one case expecting Verdict.Pass and one expecting Verdict.Fail, so the rig is shown to be able to fail"
                .into(),
        );
    }
    Ok(out)
}

// ---- static check (drift) ----

/// Checks the rig of concrete ought `i` without running anything but its top level and
/// `main()`. Returns the names of the rigs it loads. `Err` is why the ought is BROKEN.
pub fn check(ws: &Workspace, i: usize) -> Result<BTreeSet<String>, String> {
    let ought = &ws.spec.oughts[i];
    let name = &ought.name;
    let rig_star = ws.project.rig_dir(name).join("rig.star");
    if !rig_star.is_file() {
        return Err(format!(".oughta/rigs/{name}/rig.star is missing"));
    }
    if ws.ignores.is_ignored(&rig_star, false) {
        return Err(format!(
            ".oughta/rigs/{name}/rig.star is matched by a .gitignore, so it can't be hashed"
        ));
    }
    let (session, built) = load_and_build(ws, i, Instant::now() + DRILL_TIMEOUT, |_, _, _, _| ());
    built?;
    Ok(session.loaded_rigs.into_inner())
}

/// Loads the rig of concrete ought `i` and builds it under `deadline`, then runs `f` with it.
/// `Err` is why it couldn't be loaded or built; the session comes back either way.
fn load_and_build<'a, R>(
    ws: &'a Workspace,
    i: usize,
    deadline: Instant,
    f: impl for<'v> FnOnce(&Session, &FrozenModule, Built<'v>, &mut Evaluator<'v, '_, '_>) -> R,
) -> (Session<'a>, Result<R, String>) {
    let ought = &ws.spec.oughts[i];
    let session = Session::new(ws, deadline);
    let _watch = Watch::start(Stuck::Rig(ought.name.clone()), session.deadline.clone());
    let rig_star = ws.project.rig_dir(&ought.name).join("rig.star");
    let checked = ought.checked.clone().expect("concrete");
    let result = session
        .eval_file(&rig_star, Base::Rig(ought.name.clone()))
        .and_then(|module| {
            Module::with_temp_heap(|m| {
                let mut eval = Evaluator::new(&m);
                eval.set_print_handler(&session.printed);
                instrument(&mut eval, &session);
                let rig = call_main(&module, &mut eval)?;
                let built = build(rig, &checked, &mut eval)?;
                Ok(f(&session, &module, built, &mut eval))
            })
        });
    (session, result)
}

// ---- running ----

/// Everything a reading or drill of one ought needs from the runner.
pub struct Invocation<'a> {
    pub ws: &'a Workspace,
    pub i: usize,
    pub env: Arc<ReadingEnv>,
    pub previous: Option<PreviousData>,
    /// The store copy the reading works on (G4).
    pub store: Arc<Mutex<StoreSlot>>,
}

/// A cue or probe call: its result and how long it took.
pub struct Timed<T> {
    pub result: Result<T, Failure>,
    pub elapsed: Duration,
}

pub struct ReadOutcome {
    /// `None` when there's no cue or it was skipped.
    pub cue: Option<Timed<bool>>,
    /// `None` when the cue said no or failed.
    pub probe: Option<Timed<(VerdictKind, String)>>,
    pub printed: String,
}

/// A drill case that didn't get its expected kind, or a reason with the text it expects (case
/// numbers start at 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    pub case: usize,
    pub expected: VerdictKind,
    pub expected_reason_contains: Option<String>,
    pub got: VerdictKind,
    pub reason: String,
}

impl Mismatch {
    /// `case 2: expected Fail containing "text", got Pass`, plus the reason it gave.
    pub fn describe(&self) -> String {
        let containing = match &self.expected_reason_contains {
            Some(text) => format!(" containing {text:?}"),
            None => String::new(),
        };
        let mut s = format!(
            "case {}: expected {}{containing}, got {}",
            self.case,
            verdict::kind_name(self.expected),
            verdict::kind_name(self.got)
        );
        if !self.reason.is_empty() {
            s.push_str(&format!(" ({})", self.reason));
        }
        s
    }
}

pub enum DrillOutcome {
    /// The rig has no drill probe: `oughta drill` falls back to the real probe.
    NoDrillProbe,
    /// Case number (1-based), expected and actual kind of each mismatched case, and what the
    /// drill probe printed.
    Ran(Result<Vec<Mismatch>, Failure>, String),
}

impl Invocation<'_> {
    fn name(&self) -> &str {
        &self.ws.spec.oughts[self.i].name
    }

    /// Loads the rig and builds it under `deadline`, then runs `f` with it.
    fn with_rig<R>(
        &self,
        deadline: Instant,
        on_error: impl FnOnce(Failure) -> R,
        f: impl for<'v> FnOnce(&Session, &FrozenModule, Built<'v>, &mut Evaluator<'v, '_, '_>) -> R,
    ) -> R {
        let (session, result) = load_and_build(self.ws, self.i, deadline, f);
        result.unwrap_or_else(|e| on_error(classify(&session, e)))
    }

    /// A reading: the cue (unless skipped or absent), then the probe if the cue said yes.
    /// `probe_limit` caps the probe's time (drill fallbacks).
    pub fn read(&self, skip_cue: bool, probe_limit: Option<Duration>) -> ReadOutcome {
        let start = Instant::now();
        let first_deadline = start
            + match probe_limit {
                Some(l) => l,
                // Loading the rig and calling main() get the same 5 seconds as when checking drift.
                None => DRILL_TIMEOUT,
            };
        // A timeout under `probe_limit` is the drill's when that limit ends first.
        let drill_timeout = |failure: Failure, by_drill: bool| match failure {
            Failure::Timeout if by_drill => Failure::DrillTimeout,
            other => other,
        };
        self.with_rig(
            first_deadline,
            |failure| ReadOutcome {
                cue: None,
                probe: Some(Timed {
                    result: Err(drill_timeout(failure, probe_limit.is_some())),
                    elapsed: Duration::ZERO,
                }),
                printed: String::new(),
            },
            |session, module, built, eval| {
                let mut out = ReadOutcome {
                    cue: None,
                    probe: None,
                    printed: String::new(),
                };
                if let Some((cue, sig)) = &built.cue
                    && !skip_cue
                {
                    // The limit and the cue's time start at the same instant, so a cue stopped
                    // at its limit never reports less than the limit.
                    let started = Instant::now();
                    *session.deadline.lock().unwrap() = started + CUE_TIMEOUT;
                    let timed = self.call(
                        session,
                        module,
                        &built,
                        eval,
                        *cue,
                        sig,
                        None,
                        Role::Cue,
                        started,
                    );
                    let timed = Timed {
                        elapsed: timed.elapsed,
                        result: timed.result.and_then(|v| {
                            v.unpack_bool().ok_or_else(|| {
                                Failure::Starlark(format!("the cue returned `{v}`, not a bool"))
                            })
                        }),
                    };
                    let fire = matches!(timed.result, Ok(true));
                    out.cue = Some(timed);
                    if !fire {
                        out.printed = session.printed.take();
                        return out;
                    }
                }
                // The probe's own limit holds; `probe_limit` can only end it sooner.
                let started = Instant::now();
                let own = started + built.probe_timeout;
                let (deadline, by_drill) = match probe_limit {
                    Some(l) if start + l < own => (start + l, true),
                    _ => (own, false),
                };
                *session.deadline.lock().unwrap() = deadline;
                let (probe, sig) = &built.probe;
                let timed = self.call(
                    session,
                    module,
                    &built,
                    eval,
                    *probe,
                    sig,
                    None,
                    Role::Probe,
                    started,
                );
                out.probe = Some(Timed {
                    elapsed: timed.elapsed,
                    result: timed
                        .result
                        .and_then(|v| verdict_of(v))
                        .map_err(|f| drill_timeout(f, by_drill)),
                });
                out.printed = session.printed.take();
                out
            },
        )
    }

    /// Runs the drill probe once per case under one 5-second deadline.
    pub fn drill(&self) -> DrillOutcome {
        let deadline = Instant::now() + DRILL_TIMEOUT;
        let drill_timeout = |failure| match failure {
            Failure::Timeout => Failure::DrillTimeout,
            other => other,
        };
        self.with_rig(
            deadline,
            |failure| DrillOutcome::Ran(Err(drill_timeout(failure)), String::new()),
            |session, module, built, eval| {
                let Some((f, sig, cases)) = &built.drill else {
                    return DrillOutcome::NoDrillProbe;
                };
                let mut mismatches = Vec::new();
                for (n, case) in cases.iter().enumerate() {
                    let timed = self.call(
                        session,
                        module,
                        &built,
                        eval,
                        *f,
                        sig,
                        Some(case.input),
                        Role::DrillProbe,
                        Instant::now(),
                    );
                    match timed.result.and_then(|v| verdict_of(v)) {
                        Ok((kind, reason))
                            if kind == case.expected
                                && case
                                    .expected_reason_contains
                                    .as_ref()
                                    .is_none_or(|text| reason.contains(text.as_str())) => {}
                        Ok((kind, reason)) => mismatches.push(Mismatch {
                            case: n + 1,
                            expected: case.expected,
                            expected_reason_contains: case.expected_reason_contains.clone(),
                            got: kind,
                            reason,
                        }),
                        Err(e) => {
                            return DrillOutcome::Ran(
                                Err(drill_timeout(e)),
                                session.printed.take(),
                            );
                        }
                    }
                }
                DrillOutcome::Ran(Ok(mismatches), session.printed.take())
            },
        )
    }

    /// Calls one rig function with its injected parameters; its time counts from `start`, the
    /// instant its limit was set from.
    #[allow(clippy::too_many_arguments)]
    fn call<'v>(
        &self,
        session: &Session,
        module: &FrozenModule,
        built: &Built<'v>,
        eval: &mut Evaluator<'v, '_, '_>,
        f: Value<'v>,
        sig: &[(String, ParamRole)],
        drill_input: Option<Value<'v>>,
        role: Role,
        start: Instant,
    ) -> Timed<Value<'v>> {
        let fail = |failure| Timed {
            result: Err(failure),
            elapsed: start.elapsed(),
        };
        let heap = eval.heap();
        let mut declared_env = Vec::new();
        let mut named: Vec<(&str, Value<'v>)> = Vec::new();
        let mut ctx_at = None;
        for (name, role) in sig {
            match role {
                ParamRole::Ctx(_) => {
                    ctx_at = Some(named.len());
                    named.push((CONTEXT_PARAMETER, Value::new_none()));
                }
                ParamRole::DrillInput(_) => match drill_input {
                    Some(v) => named.push((name.as_str(), v)),
                    None => continue,
                },
                ParamRole::Env { name, required } => match std::env::var(name) {
                    Ok(v) => {
                        declared_env.push((name.clone(), v.clone()));
                        named.push((name.as_str(), heap.alloc(v)));
                    }
                    Err(std::env::VarError::NotUnicode(_)) => {
                        return fail(Failure::Starlark(format!(
                            "environment variable {name} is not valid Unicode"
                        )));
                    }
                    Err(_) if *required => {
                        return fail(Failure::MissingEnvironmentVariable(name.clone()));
                    }
                    Err(_) => {}
                },
            }
        }
        let in_drill = drill_input.is_some();
        let loaded_rigs: Vec<(String, FrozenModule)> = session
            .loaded_rigs
            .borrow()
            .iter()
            .filter_map(|name| {
                let file = self.ws.project.rig_dir(name).join("rig.star");
                let module = session.modules.borrow().get(&file).cloned()?;
                Some((name.clone(), module))
            })
            .collect();
        let records = match (&built.store_ty, loaded_rigs.is_empty()) {
            (None, true) => Vec::new(),
            _ => record_types(session, module, eval),
        };
        let store_records = match &built.store_ty {
            Some(_) => records.clone(),
            None => Vec::new(),
        };
        let shared_dir = self.ws.project.shared_dir();
        let shared: Vec<(String, FrozenModule)> = session
            .modules
            .borrow()
            .iter()
            .filter(|(file, _)| file.starts_with(&shared_dir))
            .map(|(file, module)| {
                (
                    crate::project::slash_relative(file, &self.ws.project.root),
                    module.clone(),
                )
            })
            .collect();
        let inner = CtxInner {
            role: role.context_role(),
            ought_name: self.name().to_string(),
            root: self.env.project_root.clone(),
            env: self.env.clone(),
            deadline: session.deadline.clone(),
            declared_env,
            previous: if in_drill {
                None
            } else {
                self.previous.clone()
            },
            store: if in_drill {
                Arc::new(Mutex::new(StoreSlot::default()))
            } else {
                self.store.clone()
            },
            store_ty: built.store_ty.clone(),
            store_records,
            writable: !in_drill,
            loaded: Arc::new(LoadedRigs {
                rigs: loaded_rigs,
                records,
                shared,
            }),
        };
        if let Some(at) = ctx_at {
            named[at].1 = heap.alloc(Ctx {
                inner: Arc::new(inner),
            });
        }
        let result = eval.eval_function(f, &[], &named);
        let elapsed = start.elapsed();
        if INTERRUPTED.load(Ordering::Relaxed) {
            return Timed {
                result: Err(Failure::Interrupted),
                elapsed,
            };
        }
        if Instant::now() >= *session.deadline.lock().unwrap() {
            return Timed {
                result: Err(Failure::Timeout),
                elapsed,
            };
        }
        Timed {
            result: result.map_err(|e| Failure::Starlark(starlark_message(&e))),
            elapsed,
        }
    }
}

/// Checks the function given to `SharedFixture`: it takes one parameter, `ctx`, typed
/// `SharedFixtureContext`.
pub(crate) fn check_creating_function(f: Value) -> Result<(), String> {
    let DocItem::Member(DocMember::Function(doc)) = f.documentation() else {
        return Err(format!(
            "SharedFixture takes a function defined with def, not `{f}`"
        ));
    };
    let shown = f.to_string();
    let name = shown
        .rsplit_once('.')
        .map_or(shown.as_str(), |(_, name)| name);
    let params: Vec<_> = doc.params.regular_params().collect();
    let fits = doc.params.args.is_none()
        && doc.params.kwargs.is_none()
        && params.len() == 1
        && params[0].name == CONTEXT_PARAMETER
        && context::context_of_param(&params[0].typ) == Some((ContextRole::SharedFixture, None));
    if !fits {
        return Err(format!(
            "the function `{name}` given to SharedFixture must take one parameter, `ctx: SharedFixtureContext`"
        ));
    }
    Ok(())
}

/// Creates the value of the shared fixture `name` in `file` (relative to the project root) under
/// `deadline`: loads the file anew and calls the fixture's function with a
/// `SharedFixtureContext`, watched like a rig (E0421).
pub(crate) fn create_shared_fixture(
    ws: &Workspace,
    env: &Arc<ReadingEnv>,
    file: &str,
    name: &str,
    deadline: Instant,
) -> Result<OwnedFrozenValue, fixture::SharedFixtureError> {
    use fixture::{SharedFixtureError, SharedFixtureErrorKind};
    let session = Session::new(ws, deadline);
    let _watch = Watch::start(
        Stuck::SharedFixture(format!("`{name}` in {file}")),
        session.deadline.clone(),
    );
    let ended = |message: String| {
        if INTERRUPTED.load(Ordering::Relaxed) {
            SharedFixtureError {
                kind: SharedFixtureErrorKind::Failed,
                message: "interrupted".into(),
            }
        } else if Instant::now() >= deadline {
            SharedFixtureError {
                kind: SharedFixtureErrorKind::TimedOut,
                message: format!(
                    "the shared fixture `{name}` in {file} wasn't created within its timeout_in_ms"
                ),
            }
        } else {
            SharedFixtureError {
                kind: SharedFixtureErrorKind::Failed,
                message,
            }
        }
    };
    let module = session
        .eval_file(&ws.project.root.join(file), Base::Shared)
        .map_err(ended)?;
    let Ok(declared) = module.get(name) else {
        return Err(ended(format!("{file} has no `{name}`")));
    };
    Module::with_temp_heap(|m| {
        let mut eval = Evaluator::new(&m);
        eval.set_print_handler(&session.printed);
        instrument(&mut eval, &session);
        let declared = context::frozen_in(&declared, &eval);
        let Some(fixture) = fixture::SharedFixtureValue::from_value(declared) else {
            return Err(ended(format!("`{name}` in {file} isn't a SharedFixture")));
        };
        let ctx = eval.heap().alloc(Ctx {
            inner: Arc::new(CtxInner {
                role: ContextRole::SharedFixture,
                ought_name: String::new(),
                root: ws.project.root.clone(),
                env: env.clone(),
                deadline: session.deadline.clone(),
                declared_env: Vec::new(),
                previous: None,
                store: Arc::new(Mutex::new(StoreSlot::default())),
                store_ty: None,
                store_records: Vec::new(),
                writable: false,
                loaded: Arc::new(LoadedRigs::default()),
            }),
        });
        let result = eval.eval_function(fixture.create_value, &[ctx], &[]);
        if INTERRUPTED.load(Ordering::Relaxed) || Instant::now() >= deadline {
            return Err(ended(String::new()));
        }
        let value = result.map_err(|e| ended(starlark_message(&e)))?;
        fixture::frozen_json(value, &mut eval).map_err(ended)
    })
}

fn classify(session: &Session, message: String) -> Failure {
    if INTERRUPTED.load(Ordering::Relaxed) {
        Failure::Interrupted
    } else if Instant::now() >= *session.deadline.lock().unwrap() {
        Failure::Timeout
    } else {
        Failure::Starlark(message)
    }
}

fn verdict_of(v: Value) -> Result<(VerdictKind, String), Failure> {
    match v.downcast_ref::<StarVerdict>() {
        Some(verdict) => verdict.as_returned().map_err(Failure::Starlark),
        None => Err(Failure::Starlark(format!(
            "the probe returned `{v}`, not a Verdict"
        ))),
    }
}

/// The record types of the rig's modules, to rebuild a stored value with.
fn record_types<'v>(
    session: &Session,
    module: &FrozenModule,
    eval: &mut Evaluator<'v, '_, '_>,
) -> Vec<OwnedFrozenValue> {
    let mut modules = vec![module.clone()];
    modules.extend(session.modules.borrow().values().cloned());
    let mut found = Vec::new();
    for m in modules {
        for name in m.names() {
            let Ok(v) = m.get(name.as_str()) else {
                continue;
            };
            let value = context::frozen_in(&v, eval);
            // A record type is callable, so its Starlark type is "function".
            if value.get_type() == "function"
                && types::ty_of_type_value(value, eval.heap()).is_some()
            {
                found.push(v);
            }
        }
    }
    found
}

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/rig_api_has_no_probe_types/unit.rs"]
mod rig_api_has_no_probe_types;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/fixed_time_limits/unit.rs"]
mod fixed_time_limits;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/rig_chains_limited_to_1000_links/unit.rs"]
mod rig_chains_limited_to_1000_links;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/rig_nesting_limited_to_100_levels/unit.rs"]
mod rig_nesting_limited_to_100_levels;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/shared/rust/unit/rig.rs"]
mod unit_helpers;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/api_methods_named_verb_then_object/unit.rs"]
mod api_methods_named_verb_then_object;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/api_names_spelled_out/unit.rs"]
mod api_names_spelled_out;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/shared/rust/naming.rs"]
mod naming;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/api_changes_designed_in_an_ought_first/unit.rs"]
mod api_changes_designed_in_an_ought_first;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/upper_case_only_for_immutable_values/unit.rs"]
mod upper_case_only_for_immutable_values;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/rig_load_has_five_seconds/unit.rs"]
mod rig_load_has_five_seconds;

#[cfg(all(test, rigs))]
#[path = "../../.oughta/rigs/rig_globals/unit.rs"]
mod rig_globals;
