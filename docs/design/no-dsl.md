# Design note: no DSL

**Decision.** The spec is prose only, and checks are small programs (rigs). There is no checking DSL and no built-in probe types ("http_status", "file_exists", "max_age").

**Why.**
- A DSL is never finished: every new kind of check needs a new keyword, and the spec turns into a programming language with none of a language's tools.
- Built-in probe types decide what can be checked. A rig can check anything a command can reach: code, files, services, machines, sensors.
- Keeping logic out of the spec keeps intent readable. A human reads `oughts/` as plain statements; how each is checked lives in its rig.
- Agents write small programs reliably; they're the ones writing rigs.

**Consequences.**
- The spec has three fields: `intent`, `checked`, `wip`.
- Every concrete ought has a rig, even a short one: a function in `.oughta/shared/` that judges a command's result covers the common case for every rig that loads it.
- Drift detection links the prose and the program: changing either is visible until the change is accepted with `oughta lock`.
