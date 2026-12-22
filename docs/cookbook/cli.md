# Cookbook: an ought over a command-line program

The check runs the real program on sample inputs kept in the rig folder and compares its exit code, standard output and standard error with what each sample must give: a golden file next to it holds the expected output. The samples and golden files are inside the hashing boundary, so editing them is drift.

Runnable project: `examples/cookbook/cli/`.

```text
cd examples/cookbook/cli
oughta drill
oughta run -v
```

## The spec

```yaml
# oughts/cli.yaml
intent: The command-line tool does what its users expect.

counts_words:
  intent: >
    wordcount FILE prints the number of words in FILE, words being separated by any whitespace,
    and exits 0; for a file that doesn't exist, it exits 1 with an error naming the file.
  checked: always
```

## The samples

```text
.oughta/rigs/counts_words/samples/
├── two_lines.txt    two lines, three words
├── two_lines.out    3
├── empty.txt        an empty file
├── empty.out        0
├── accents.txt      three words with non-ASCII letters, separated by spaces, a tab and blank lines
├── accents.out      3
└── missing.out      empty: missing.txt doesn't exist, and the program prints nothing on stdout
```

## The rig

```python
# .oughta/rigs/counts_words/rig.star
# counts_words: runs the real program on the samples in this rig's folder and compares what it
# prints with the golden file next to each sample. The samples and golden files are inside the
# hashing boundary, so editing them is drift.

PROGRAM = ["cargo", "run", "-q", "--"]
SAMPLES = ".oughta/rigs/counts_words/samples/"

# Each case: a sample name (SAMPLES + NAME.txt is the input, NAME.out what it must print) and the
# exit code it must give. missing.txt doesn't exist.
CASES = [("two_lines", 0), ("empty", 0), ("accents", 0), ("missing", 1)]

# One run of the program next to what it must do.
Row = record(file = str, exit_code = int, stdout = str, stderr = str, want_exit = int, want_stdout = str)

# The decision logic, shared by the probe and the drill probe.
def judge(rows: list[Row]) -> Verdict:
    wrong = []
    for row in rows:
        stdout = row.stdout.replace("\r\n", "\n")
        if row.exit_code != row.want_exit:
            wrong.append("%s: exit code %d, expected %d: %s" % (row.file, row.exit_code, row.want_exit, row.stderr.strip()))
        elif stdout != row.want_stdout:
            wrong.append("%s: printed %r, expected %r" % (row.file, stdout, row.want_stdout))
        elif row.want_exit != 0 and row.file not in row.stderr:
            wrong.append("%s: the error doesn't name the file: %r" % (row.file, row.stderr.strip()))
    if wrong:
        return Verdict.Fail("; ".join(wrong))
    return Verdict.Pass

def probe(ctx: ProbeContext) -> Verdict:
    rows = []
    for name, want_exit in CASES:
        golden = ctx.read_file(SAMPLES + name + ".out")
        if not golden.is_ok:
            return Verdict.Unknown("no golden file for %s: %s" % (name, golden.error.message))
        file = SAMPLES + name + ".txt"
        result = ctx.run_command(PROGRAM + [file])
        if not result.is_ok:
            return Verdict.Unknown(result.error.message)
        out = result.value
        rows.append(Row(file = file, exit_code = out.exit_code, stdout = out.standard_output,
                        stderr = out.standard_error, want_exit = want_exit, want_stdout = golden.value))
    return judge(rows)

def drill_case(param: list[Row]) -> Verdict:
    return judge(param)

def two_lines(exit_code: int, stdout: str) -> Row:
    return Row(file = "two_lines.txt", exit_code = exit_code, stdout = stdout, stderr = "", want_exit = 0, want_stdout = "3\n")

def missing(exit_code: int, stderr: str) -> Row:
    return Row(file = "missing.txt", exit_code = exit_code, stdout = "", stderr = stderr, want_exit = 1, want_stdout = "")

NOT_FOUND = "wordcount: missing.txt: No such file or directory (os error 2)\n"

def main() -> Rig:
    return (
        Rig()
        .probe(probe, timeout_in_ms = 300000)
        .drill_probe(drill_case, cases = [
            ([two_lines(0, "3\n"), missing(1, NOT_FOUND)], Verdict.Pass),
            ([two_lines(0, "3\r\n")], Verdict.Pass),
            ([two_lines(0, "2\n")], Verdict.Fail),
            ([two_lines(101, "")], Verdict.Fail),
            ([missing(0, "")], Verdict.Fail),
            ([missing(1, "no such file\n")], Verdict.Fail),
        ])
    )
```

The probe builds one row per sample (exit code, stdout, stderr, and what they must be), and one `judge(rows)` decides for both the probe and the drill probe, whose cases are rows like the probe's.

## The red step

The drill cases show `judge` can fail; the red run shows the program is really run and compared. Before the program counts words separated by any whitespace, for example while it splits on spaces only, the real probe fails:

```text
oughta run counts_words --skip-cue --drift MISSING -v
✗ FAIL     counts_words  0.8s · drift MISSING
           .oughta/rigs/counts_words/samples/two_lines.txt: printed "2\n", expected "3\n"; .oughta/rigs/counts_words/samples/empty.txt: printed "1\n", expected "0\n"
```

## Notes

- To check another behavior, add a sample and its golden file, and a case to `CASES`. Changing a golden file to match new output is changing what the program must do: check it against the intent before `oughta lock`.
- `PROGRAM` is how the project runs its program: `cargo run -q --` here; for a script, the interpreter and the script, such as `["python", "-B", "tool.py"]` or `["node", "tool.js"]`, with the interpreter pinned (`oughta help cookbook/pinning`).
- Normalize only what may differ between systems, such as `\r\n` line endings on Windows; compare the rest exactly.
- `checked: always` suits a program that builds and runs in a second or two. For a slow build or a slow program, give the ought a cue that fires when its source changes (`oughta help rig`).
