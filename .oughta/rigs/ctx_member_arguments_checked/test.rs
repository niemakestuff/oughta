use crate::helpers::rig_runtime::*;

#[test]
fn ctx_member_arguments_checked() {
    for (call, why) in [
        (
            "c.read_file(\"a\", \"b\")",
            "ctx.read_file takes at most 1 argument",
        ),
        (
            "c.run_command([\"git\"], 1000, \"sub\", \"input\", 2)",
            "ctx.run_command takes at most 4 arguments",
        ),
        (
            "c.read_file(where = \"a\")",
            "ctx.read_file has no parameter `where`",
        ),
        (
            "c.run_command([\"git\"], 1000, timeout_in_ms = 1000)",
            "ctx.run_command got `timeout_in_ms` twice",
        ),
        // First arguments are position-only, as the typechecker has them.
        (
            "c.read_file(path = \"a\")",
            "ctx.read_file takes `path` by position, not by name",
        ),
        (
            "c.read_file(\"a\", path = \"a\")",
            "ctx.read_file takes `path` by position, not by name",
        ),
        (
            "c.run_command(arguments = [\"git\"])",
            "ctx.run_command takes `arguments` by position, not by name",
        ),
        (
            "c.write_store(value = 1)",
            "ctx.write_store takes `value` by position, not by name",
        ),
        (
            "c.create_context_for_rig(name = \"x\")",
            "ctx.create_context_for_rig takes `name` by position, not by name",
        ),
        ("c.read_file()", "ctx.read_file needs `path`"),
        ("c.read_file(1)", "ctx.read_file takes a path string"),
        ("c.list_files(1)", "ctx.list_files takes a path string"),
        (
            "c.hash_files(\"a\")",
            "ctx.hash_files takes a list of strings",
        ),
        (
            "c.hash_files([\"a\", 1])",
            "ctx.hash_files: every argument must be a string",
        ),
        (
            "c.use_shared_fixture(\"x\")",
            "ctx.use_shared_fixture takes a SharedFixture declared in .oughta/shared/, not `\"x\"`",
        ),
        (
            "c.create_context_for_rig(1)",
            "ctx.create_context_for_rig takes an ought name",
        ),
        (
            "c.create_context_for_rig(\"x\", subject_root = 1)",
            "subject_root must be a string",
        ),
    ] {
        assert_error(
            &probe_rig(
                "",
                &format!("    c = any_of(ctx)\n    {call}\n    return Verdict.Pass"),
            ),
            why,
        );
    }
}
