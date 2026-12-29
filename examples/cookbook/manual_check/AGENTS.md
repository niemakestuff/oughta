# Agents

- Never write or change reviews/onboarding.md: a person writes it after walking through the onboarding flow (`oughts/onboarding.yaml`, onboarding_reviewed).

<!-- oughta:start -->
## oughta
This project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.
Every request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.
Found a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.
<!-- oughta:end -->
