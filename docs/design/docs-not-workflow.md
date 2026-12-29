# Design note: docs, not a workflow

**Decision.** `oughta` guides agents through its docs and through its own output at the moment they act (`oughta lock`, `drill`, `run`), not by driving them through a workflow, reviewing each lock or auditing each request. When agents keep missing a documented way, the fix is to put the rule where they act, or to have the command they run notice the miss.

**Why.**
- In December 2026, Claude Sonnet got the same requests on 8 small projects under six versions of `oughta`, each request in a new session, 4 times each: plain docs; docs plus an audit after each request; hints and gates in the tool's output; a workflow that drove the agent step by step; a review at each lock; and plain docs with the missed rules moved to where agents act, plus a note from `oughta lock`.
- None of the process-heavy versions made agents follow the documented ways more than plain docs did. An audit after each request cost about 4 times as much as plain docs, a review at each lock about 3 times, and the workflow about 7 times.
- Agents did read the docs. The misses came from rules sitting in a page's trailing notes, from rules worded against the rest of the docs, and from advice that wasn't in front of the agent when it wrote the ought. Moving those rules and adding one note at lock raised the documented ways followed by 10 points (95% interval 5 to 15) at the same cost; the ways agents had kept missing went from 7% to 75% followed.
- Every version kept the requirements (hidden tests passed) and caught most planted bugs. The versions differed in how the checks were made, not in whether they passed.

**Consequences.**
- A miss that agents repeat is a docs or tool bug: find where the agent was when it missed the rule, and put the rule there (a recipe step, an example, a note from the command it runs).
- `oughta` has no workflow engine, no built-in reviewer and no audit loop. An audit stays something a person asks for (`oughta help audit`).
