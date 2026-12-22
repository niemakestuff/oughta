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
}
