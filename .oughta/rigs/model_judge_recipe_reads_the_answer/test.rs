use crate::helpers::cookbook::*;

#[test]
fn model_judge_recipe_reads_the_answer() {
    let (d, r) = fresh("model_judge");
    let bin = d.path().join("judge");
    std::fs::create_dir(&bin).unwrap();
    let judge = fake_judge(&bin);
    let judge = judge.to_str().unwrap();
    let answer = |stdout: &str, stderr: &str, code: i32| {
        std::fs::write(bin.join("answer.txt"), stdout).unwrap();
        std::fs::write(bin.join("error.txt"), stderr).unwrap();
        std::fs::write(bin.join("exit_code.txt"), code.to_string()).unwrap();
        verdict(&r, "error_messages_help", &[("JUDGE", judge)])
    };
    assert_eq!(answer("PASS\n", "", 0).0, "PASS");
    // The judge gets the exact model, and on its standard input a prompt holding the rubric and
    // the messages.
    let arguments = std::fs::read_to_string(bin.join("arguments.txt")).unwrap();
    let arguments: Vec<&str> = arguments.split("\n<end of argument>\n").collect();
    assert_eq!(
        arguments,
        ["--print", "--model", "claude-opus-5-5"],
        "{arguments:?}"
    );
    let prompt = std::fs::read_to_string(bin.join("input.txt")).unwrap();
    let rubric = std::fs::read_to_string(r.join(".oughta/rigs/error_messages_help/rubric.md"));
    let messages = std::fs::read_to_string(r.join("messages/errors.txt"));
    for part in [rubric.unwrap(), messages.unwrap()] {
        assert!(prompt.contains(part.trim()), "{prompt}");
    }
    // Only the last line is the answer.
    assert_eq!(
        answer("Each message is calm and says what to do.\nPASS\n", "", 0).0,
        "PASS"
    );
    assert_eq!(
        answer(
            "FAIL: \"Invalid date\" doesn't say what to do next\n",
            "",
            0
        ),
        (
            "FAIL".to_string(),
            "\"Invalid date\" doesn't say what to do next".to_string()
        )
    );
    let (v, reason) = answer("Mostly fine, I think.\n", "", 0);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "the judge's answer isn't PASS or FAIL: Mostly fine, I think."
        )
    );
    let (v, reason) = answer("FAIL:\n", "", 0);
    assert_eq!(v, "UNKNOWN", "{reason}");
    let (v, reason) = answer("", "API Error: 529 overloaded\n", 1);
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "the judge failed (exit code 1): API Error: 529 overloaded"
        )
    );
    // JUDGE isn't set: the recipe has no default judge.
    let (_, rows) = read_rows(&r, &["error_messages_help", "--skip-cue"], &[], &["JUDGE"]);
    assert_eq!(
        rows["error_messages_help"],
        (
            "UNKNOWN".to_string(),
            "set JUDGE to the command that asks the model".to_string()
        )
    );
    // JUDGE names no command.
    let (v, reason) = verdict(
        &r,
        "error_messages_help",
        &[("JUDGE", "oughta-test-no-such-judge")],
    );
    assert_eq!(
        (v.as_str(), reason.as_str()),
        (
            "UNKNOWN",
            "command `oughta-test-no-such-judge` not found on PATH"
        )
    );
}
