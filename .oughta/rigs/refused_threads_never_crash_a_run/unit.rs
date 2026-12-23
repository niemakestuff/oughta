use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A stack no system can give: every thread asking for one this big is refused.
const REFUSED: usize = 1 << 50;

#[test]
fn refused_threads_never_crash_a_run() {
    assert!(
        std::thread::Builder::new()
            .stack_size(REFUSED)
            .spawn(|| {})
            .is_err(),
        "the system starts a thread with a {REFUSED}-byte stack"
    );
    let here = std::thread::current().id();

    // The pools reading oughts, working out drift and writing results: on the calling thread.
    let doubled = crate::drift::par_map_on(4, REFUSED, 10, |i| {
        assert_eq!(std::thread::current().id(), here);
        i * 2
    });
    assert_eq!(doubled, (0..10).map(|i| i * 2).collect::<Vec<_>>());
    let done = AtomicUsize::new(0);
    crate::drift::on_threads(4, REFUSED, || {
        done.fetch_add(1, Ordering::Relaxed);
    });
    assert_eq!(
        done.load(Ordering::Relaxed),
        1,
        "the calling thread did it once"
    );

    // The thread a command runs on: the calling thread.
    let ran = crate::on_own_stack(REFUSED, move || {
        Ok(u8::from(std::thread::current().id() == here))
    });
    assert!(matches!(ran, Ok(Ok(1))), "{ran:?}");

    // A shared fixture's creation: on the calling thread, before it returns.
    let created = std::sync::Arc::new(AtomicUsize::new(0));
    let made = created.clone();
    let thread = crate::drift::start_or_run_here(REFUSED, move || {
        made.store(1, Ordering::Relaxed);
    });
    assert!(thread.is_none());
    assert_eq!(created.load(Ordering::Relaxed), 1);

    // A command's output: no thread reads it, so the command isn't started.
    let (read, write) = std::io::pipe().unwrap();
    assert!(spawn_reader(read, write, REFUSED).is_err());
    // Its standard input: no thread writes it, so the command isn't started either.
    let (_read, write) = std::io::pipe().unwrap();
    assert!(spawn_writer(write, b"input".to_vec(), REFUSED).is_err());
    // Through run_command: CouldNotStart, and the command never ran.
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("ran");
    for (input, reader, writer) in [
        (None, REFUSED, READER_STACK),
        (Some(&b"input"[..]), REFUSED, READER_STACK),
        (Some(&b"input"[..]), READER_STACK, REFUSED),
    ] {
        let result = run_marking(dir.path(), input, reader, writer);
        let Err(e) = result else {
            panic!("started with {input:?}, {reader}, {writer}: {result:?}");
        };
        assert_eq!(e.kind, CommandErrorKind::CouldNotStart, "{e:?}");
        assert!(
            !marker.exists(),
            "the command ran with {input:?}, {reader}, {writer}"
        );
    }
    // Given its threads, the same command runs: the cases above show a refusal.
    for input in [None, Some(&b"input"[..])] {
        let ran = run_marking(dir.path(), input, READER_STACK, READER_STACK);
        assert!(matches!(&ran, Ok(out) if out.exit_code == 0), "{ran:?}");
        assert!(marker.exists(), "{input:?}");
        std::fs::remove_file(&marker).unwrap();
    }

    // The watchdog: refused, it's started with a later watch, and the run goes on.
    static STARTED: AtomicUsize = AtomicUsize::new(0);
    fn count() {
        STARTED.fetch_add(1, Ordering::SeqCst);
    }
    let mut started = false;
    crate::rig::start_watchdog(&mut started, REFUSED, count);
    assert!(!started);
    crate::rig::start_watchdog(&mut started, 64 * 1024, count);
    assert!(started);
    crate::rig::start_watchdog(&mut started, 64 * 1024, count);
    let waited = std::time::Instant::now();
    while STARTED.load(Ordering::SeqCst) == 0 && waited.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(100));
    assert_eq!(STARTED.load(Ordering::SeqCst), 1, "started once");
}

/// Runs a command that creates the file `ran` in `dir`, with `input` as its standard input and
/// the given stacks for the threads reading its output and writing its input.
fn run_marking(
    dir: &Path,
    input: Option<&[u8]>,
    reader_stack: usize,
    writer_stack: usize,
) -> Result<CommandOutput, CommandError> {
    let arguments: Vec<String> = if cfg!(windows) {
        ["cmd", "/c", "type nul > ran"].map(String::from).to_vec()
    } else {
        ["sh", "-c", ": > ran"].map(String::from).to_vec()
    };
    let env = minimal_environment();
    let tracker = ProcessTracker::default();
    run_with_stacks(
        &CommandSpec {
            arguments: &arguments,
            root: dir,
            cwd: dir,
            env: &env,
            timeout: Duration::from_secs(30),
            project_root: dir,
            standard_input: input,
        },
        &tracker,
        reader_stack,
        writer_stack,
    )
}
