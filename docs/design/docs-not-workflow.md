# Design note: docs, not a workflow

**Decision.** `oughta` guides agents through its docs and through its own output at the moment they act (`oughta lock`, `drill`, `run`), not by driving them through a workflow, reviewing each lock or auditing each request. When agents keep missing a documented way, the fix is to put the rule where they act, or to have the command they run notice the miss. An audit is for now and then, not for every request.

**Why.**
- In December 2026, Claude Sonnet got the same requests on 8 small projects under seven versions of `oughta`, each request in a new session, 3 or 4 times each: plain docs; docs plus an audit after each request; hints and gates in the tool's output; a workflow that drove the agent step by step; a review at each lock; plain docs with the missed rules moved to where agents act, plus a note from `oughta lock`; and that last version with one audit after the last request, which is how `oughta` is used day to day.
- None of the process-heavy versions made agents follow the documented ways more than plain docs did. An audit after each request cost about 4 times as much as plain docs, a review at each lock about 3 times, and the workflow about 7 times.
- Agents did read the docs. The misses came from rules sitting in a page's trailing notes, from rules worded against the rest of the docs, and from advice that wasn't in front of the agent when it wrote the ought. Moving those rules and adding one note at lock raised the documented ways followed by 10 points (95% interval 5 to 15) at the same cost; the ways agents had kept missing went from 7% to 75% followed. These fixes came from misses on the same tasks, so the gain is partly fitted to them; what carries over is where the misses came from. A model judged which ways were followed; no person checked its verdicts.
- One audit after the last request raised the documented ways followed by another 7 points (95% interval 1 to 13) and the ways agents had kept missing to 88%, for about $2.35 and 16 minutes more per project. It caught no more planted bugs, and agents did 7 points fewer of the steps themselves (95% interval 3 to 11).
- Every version kept nearly all the requirements (99% to 100% of hidden tests passed) and caught most planted bugs. The versions differed in how the checks were made, not in whether they passed.

| Version | Often-missed ways followed | Cost per project | Time per project |
|---|---|---|---|
| Plain docs | 7% | $2.70 | 21 min |
| Audit after each request | 46% | $11.61 | 81 min |
| Hints and gates | 16% | $2.63 | 18 min |
| Workflow | 55% | $18.60 | 83 min |
| Review at each lock | 27% | $7.67 | 35 min |
| Rules where agents act | 75% | $2.90 | 20 min |
| Same, plus one audit at the end | 88% | about $5.25 | about 36 min |

**Consequences.**
- A miss that agents repeat is a docs or tool bug: find where the agent was when it missed the rule, and put the rule there (a recipe step, an example, a note from the command it runs).
- `oughta` has no workflow engine, no built-in reviewer and no audit loop. An audit stays something a person asks for now and then (`oughta help audit`).
- A new idea for guiding agents is compared with the docs as they are plus an audit now and then, not with plain docs alone; more process per request (workflows, gates, reviews, audits) has already been tried.
