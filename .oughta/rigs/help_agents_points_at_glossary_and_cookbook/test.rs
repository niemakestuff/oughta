use crate::common;
use crate::helpers::cli_and_workflows::*;
use common::assert_has;

#[test]
fn help_agents_points_at_glossary_and_cookbook() {
    let text = help("agents");
    let topics = text
        .split("\n## Topics\n")
        .nth(1)
        .expect("help agents has a Topics section");
    assert!(!topics.contains("\n## "), "Topics is the last section");
    assert_has(
        "help agents' Topics",
        topics,
        &[
            "`oughta help guide/glossary`",
            "`oughta help cookbook/NAME`",
            "`rust_code`, `machine`, `sensor`, `native_tests`, `meta_ought`, `pinning`, `invoking`, `slow_ought`, `manual_check`, `model_judge`",
            "`oughta help`: every command and topic; `oughta help CODE` explains an error code.",
        ],
    );
}
