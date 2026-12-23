use crate::helpers::architecture::*;

#[test]
fn no_async_runtime() {
    let found = locked_among(&[
        "tokio",
        "async-std",
        "smol",
        "async-executor",
        "futures-executor",
        "async-global-executor",
    ]);
    assert!(found.is_empty(), "async runtimes: {found:?}");
    // async fn, async blocks and closures (.await only appears inside these), futures and
    // hand-written wakers.
    let files = sources_containing(&[
        "async fn",
        "async {",
        "async move",
        "async |",
        "async ||",
        ".await",
        "impl Future",
        "dyn Future",
        "std::future",
        "core::future",
        "std::task",
        "core::task",
    ]);
    assert!(files.is_empty(), "async code in {files:?}");
}
