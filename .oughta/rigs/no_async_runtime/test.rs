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
    let files = sources_containing(&["async fn", ".await"]);
    assert!(files.is_empty(), "async code in {files:?}");
}
