use super::*;

#[test]
fn outside_tests_what_counts() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    for file in [
        "test-rotate-backups.sh",
        "rotate.sh",
        "test_x.py",
        "x_test.go",
        "x.test.js",
        "FooTest.java",
        "latest.txt",
        "contest/run.sh",
        "tests/run.sh",
        "spec/helper.rb",
        "src/specs/a.rb",
        "services/api/Cargo.toml",
        ".oughta/rigs/x/test_check.py",
        ".oughta/rigs/x/Cargo.toml",
        ".oughta/rigs/loaded/test.sh",
        ".oughta/rigs/other/test.sh",
        ".oughta/shared/test_helpers.py",
    ] {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, "").unwrap();
    }
    std::fs::create_dir_all(root.join("web")).unwrap();
    let rigs = ["x", "loaded"];
    let at = |cwd: &str, command: &[&str]| {
        let arguments: Vec<String> = command.iter().map(|a| a.to_string()).collect();
        found(&arguments, root, &root.join(cwd), &rigs, true)
    };
    let of = |command: &[&str]| at("", command);

    // Project files whose name or a folder has test or spec as a word part, by their path.
    assert_eq!(
        of(&["bash", "test-rotate-backups.sh"]),
        ["test-rotate-backups.sh"]
    );
    assert_eq!(
        of(&["./test-rotate-backups.sh"]),
        ["test-rotate-backups.sh"]
    );
    for file in [
        "test_x.py",
        "x_test.go",
        "x.test.js",
        "FooTest.java",
        "tests/run.sh",
        "spec/helper.rb",
        "src/specs/a.rb",
    ] {
        assert_eq!(of(&["python", file]), [file], "{file}");
        assert_eq!(of(&[file]), [file], "{file}");
    }
    // Run by a shell's script, after variables, or by a launcher.
    assert_eq!(
        of(&["sh", "-c", "cd . && X=1 ./test-rotate-backups.sh --all"]),
        ["test-rotate-backups.sh"]
    );
    assert_eq!(of(&["timeout", "60", "./x_test.go"]), ["x_test.go"]);
    assert_eq!(of(&["env", "X=1", "node", "x.test.js"]), ["x.test.js"]);
    // Past each launcher, its options and their values.
    assert_eq!(
        of(&["nice", "-n", "10", "bash", "tests/run.sh"]),
        ["tests/run.sh"]
    );
    assert_eq!(
        of(&[
            "timeout",
            "-s",
            "KILL",
            "60",
            "nohup",
            "python",
            "test_x.py"
        ]),
        ["test_x.py"]
    );
    // Only read, or an argument of the file an interpreter runs: nothing.
    for command in [
        &["git", "ls-files", "--", "tests/run.sh", "test_x.py"][..],
        &["cat", "test_x.py"],
        &["tool", "--file=tests/run.sh"],
        &["python", "rotate.sh", "test_x.py"],
        &["sh", "-c", "grep -c x tests/run.sh"],
        // A launcher's or a runner's name that the command only reads.
        &["grep", "-c", "python", "tests/run.sh"],
        &["grep", "-q", "pytest", "ci.yml"],
        &["echo", "cargo", "test"],
        &["sh", "-c", "grep -q pytest ci.yml"],
        &["timeout", "60", "grep", "python", "tests/run.sh"],
    ] {
        assert_eq!(of(command), Vec::<String>::new(), "{command:?}");
    }
    assert_eq!(of(&["sh", "../tests/run.sh"]), Vec::<String>::new());
    assert_eq!(at("web", &["sh", "../tests/run.sh"]), ["tests/run.sh"]);
    // Not a word part, not a file, not in the project, or inside the boundary: nothing.
    for command in [
        &["bash", "rotate.sh"][..],
        &["cat", "latest.txt"],
        &["sh", "contest/run.sh"],
        &["ls", "tests"],
        &["bash", "test-missing.sh"],
        &["test", "-f", "rotate.sh"],
        &["python", ".oughta/rigs/x/test_check.py"],
        &["sh", ".oughta/rigs/loaded/test.sh"],
        &["python", ".oughta/shared/test_helpers.py"],
    ] {
        assert_eq!(of(command), Vec::<String>::new(), "{command:?}");
    }
    let outside = root.parent().unwrap().join("test_elsewhere.py");
    assert_eq!(
        of(&["python", outside.to_str().unwrap()]),
        Vec::<String>::new()
    );
    let absolute = root.join("test_x.py");
    assert_eq!(of(&["python", absolute.to_str().unwrap()]), ["test_x.py"]);
    // Another rig's folder is outside the boundary.
    assert_eq!(
        of(&["sh", ".oughta/rigs/other/test.sh"]),
        [".oughta/rigs/other/test.sh"]
    );

    // Test runners, by their words.
    for (command, shown) in [
        (&["pytest", "-q"][..], "pytest"),
        (&["python3", "-B", "-m", "pytest"], "python3 -m pytest"),
        (
            &["python", "-m", "unittest", "discover"],
            "python -m unittest",
        ),
        (&["npm", "test"], "npm test"),
        (&["npm.cmd", "run", "test"], "npm run test"),
        (&["pnpm", "test"], "pnpm test"),
        (&["yarn", "run", "test"], "yarn run test"),
        (&["npx", "jest"], "npx jest"),
        (&["npx", "--yes", "vitest", "run"], "npx vitest"),
        (&["node_modules/.bin/jest"], "jest"),
        (&["vitest"], "vitest"),
        (&["bats", "x.bats"], "bats"),
        (&["cargo", "test"], "cargo test"),
        (&["cargo", "+nightly", "test", "--workspace"], "cargo test"),
        (&["cargo", "nextest", "run"], "cargo nextest"),
        (&["go", "test", "./..."], "go test"),
        (&["node", "--test"], "node --test"),
        (&["dotnet", "test"], "dotnet test"),
        (&["mvn", "-q", "test"], "mvn test"),
        (&["./gradlew", "test"], "gradlew test"),
        (&["uv", "run", "pytest"], "pytest"),
        (&["uv", "run", "--with", "x", "pytest"], "pytest"),
        (
            &["timeout", "-k", "5", "60s", "cargo", "test"],
            "cargo test",
        ),
        (&["env", "-u", "HOME", "X=1", "go", "test"], "go test"),
        (&["sh", "-c", "find . | xargs -n 1 pytest"], "pytest"),
        (&["sh", "-c", "npm ci && npm test"], "npm test"),
        (
            &[
                "cargo",
                "test",
                "--manifest-path",
                "services/api/Cargo.toml",
            ],
            "cargo test",
        ),
        (&["cargo", "test", "--", "other::works"], "cargo test"),
    ] {
        assert_eq!(of(command), [shown], "{command:?}");
    }
    // Not running tests.
    for command in [
        &["npm", "ci"][..],
        &["cargo", "build"],
        &["go", "vet"],
        &["node", "app.js", "--test"],
        &["python", "-m", "http.server"],
    ] {
        assert_eq!(of(command), Vec::<String>::new(), "{command:?}");
    }
    // A runner whose tests are seen to be inside the boundary: in its working directory, named by
    // a path, or by a Rust test name in the module of a rig in it.
    for (cwd, command) in [
        (".oughta/rigs/x", &["pytest"][..]),
        (
            "",
            &["python", "-m", "pytest", ".oughta/rigs/x/test_check.py"],
        ),
        ("", &["node", "--test", ".oughta/rigs/x"]),
        (
            "",
            &[
                "cargo",
                "test",
                "--manifest-path",
                ".oughta/rigs/x/Cargo.toml",
            ],
        ),
        (
            "",
            &[
                "cargo", "test", "--test", "rigs", "--", "--exact", "x::works",
            ],
        ),
        (
            "",
            &["cargo", "test", "--bin", "app", "--", "hash::loaded::works"],
        ),
    ] {
        assert_eq!(at(cwd, command), Vec::<String>::new(), "{command:?}");
    }
    // A command that names a test file shows the file, not its runner.
    assert_eq!(of(&["pytest", "test_x.py"]), ["test_x.py"]);
    // Each once, in the order first named.
    assert_eq!(
        of(&["sh", "-c", "./x_test.go; ./test_x.py; ./x_test.go"]),
        ["x_test.go", "test_x.py"]
    );

    // A shared fixture's commands: only files outside .oughta/shared/, never a runner alone.
    let fixture = |command: &[&str]| {
        let arguments: Vec<String> = command.iter().map(|a| a.to_string()).collect();
        found(&arguments, root, root, &[], false)
    };
    assert_eq!(
        fixture(&["bash", "test-rotate-backups.sh"]),
        ["test-rotate-backups.sh"]
    );
    assert_eq!(fixture(&["pytest", "test_x.py"]), ["test_x.py"]);
    for command in [
        &["pytest", "-q"][..],
        &["cargo", "test", "--test", "rigs", "--", "--show-output"],
        &["cargo", "test", "--bin", "oughta", "--", "--show-output"],
        &["python", ".oughta/shared/test_helpers.py"],
    ] {
        assert_eq!(fixture(command), Vec::<String>::new(), "{command:?}");
    }
    // Then left out for a probe whose rig's folder holds them.
    assert_eq!(
        fixture(&["sh", ".oughta/rigs/x/test_check.py"]),
        [".oughta/rigs/x/test_check.py"]
    );
    assert!(in_rig_folders(".oughta/rigs/x/test_check.py", &["x"]));
    assert!(!in_rig_folders(".oughta/rigs/x/test_check.py", &["other"]));
    assert!(!in_rig_folders("tests/run.sh", &["x"]));
}
