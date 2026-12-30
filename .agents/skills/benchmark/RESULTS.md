# Results (2026-12-29)

Question: should oughta move to a workflow / inversion-of-control design, or stay with docs, to stop
agents missing documented ways and skipping steps? Answer: stay with docs, and put each rule where
the agent acts (variant F). Adopted on oughta main: 91ae532, f2baa8b, ed7177b; design note
`oughta help design/docs-not-workflow`; README Benchmarks section.

Setup: Claude Sonnet builders, 8 tasks (3 new: ledger_cli, linkcheck, kvstore; 5 existing:
pricing, oncall, notes_service, homelab, bookshop), main condition "fresh" (a new session per
request, owner answers in that session), reps f0-f3 (4 per task). Opus judge for documented ways;
hidden tests; planted bugs and mutants for catches. Full tables: report-final-fresh.md
(`python harness/report.py --reps 'f[0123]'`); normal condition (one long session): `--reps 90`.

Variants: A docs only; B docs + audit after each request; C doc-pointer hints + red gate on lock +
done gate; D workflow driver (fresh session per step, triage loop); E review at each lock;
F docs at the point of use + lock note for an intent's doc the rig never reads; N no oughta.

## Main numbers (fresh, f0-f3)

| | A | B | C | D | E | F | N |
|---|---|---|---|---|---|---|---|
| runs | 32 | 10 | 32 | 8 | 24 | 32 | 32 |
| hidden tests passed | 100% | 100% | 100% | 99% | 100% | 100% | 100% |
| documented ways (pinning items left out) | 79% | 86% | 76% | 80% | 83% | 89% | - |
| targeted (often-missed) ways followed | 7% | 46% | 16% | 55% | 27% | 75% | - |
| other ways followed | 94% | 94% | 89% | 85% | 95% | 91% | - |
| run green at the end | 91% | 100% | 100% | 88% | 92% | 100% | - |
| bugs caught by the project's checks | 92% | 94% | 91% | 96% | 92% | 95% | 90% |
| cost per run (USD) | 2.70 | 11.61 | 2.63 | 18.60 | 7.67 | 2.90 | 0.81 |
| wall time (min) | 21 | 81 | 18 | 83 | 35 | 20 | 8 |

Paired F - A (32 pairs, bootstrap 95%): documented +10 pp [+5, +15]; green +9 pp [0, +22];
caught +5 pp [-1, +12]; cost +$0.21 [-0.08, +0.53]. Without resumed trials (resumed.txt):
documented A 79%, F 89% (holds).

With vs without oughta (F vs N, 32 pairs): hidden 100% vs 100%; bugs caught by the project's own
checks 95% vs 90% (+5 pp [-0, +13]; new projects +5 [+1, +10]); cost $2.90 vs $0.81; time 20 vs
8 min; tokens 6.4M vs 1.2M.

All runs scored (2026-12-29). B and D runs are fewer (cost; B f1 and D f1 not run). One trial capped
(bookshop-E-90, $108: review re-runs on every shared-file edit). B, D and E cost 3-7x A with no gain
in documented ways beyond F. Normal condition (one long session): report-final-normal.md.

## Occasional audit (G, 2026-12-30)

G is F plus one audit and fix after the last request: `oughta` as it's used. f0-f2, 24 runs,
paired with F (report: `python harness/report.py --reps 'f[012]' --baseline F`):

| | F | G | G - F (95%) |
|---|---|---|---|
| documented ways (pinning items left out) | 87% | 95% | +7 pp [+1, +13] |
| targeted (often-missed) ways followed | 75% | 88% | |
| bugs caught by the project's checks | 95% | 96% | +1 pp [-2, +4] |
| steps kept by the agent | 87% | 81% | -7 pp [-11, -3] |
| cost per run (USD) | | | +2.35 [+1.59, +3.29] |
| wall time (min) | | | +15.7 |

Decision: the rules where agents act (F) on every request, an audit now and then (G); no
workflow, gate or review per request.

## Why the docs were missed (wf_ebff4241-d3e)

Agents read the docs (doc_reads.py). Misses came from: rules in trailing Notes (manual_check's
"say so in AGENTS.md"), rules never shown at the moment of writing the ought (README/docs
examples), a double meaning of "decision" (reading of a request vs how code is built), and
conflicting pages (pinning: "the rig writer's choice" vs "pin it"). The pinning rubric item was
unfair (docs allow unpinned; examples unpinned; no uv) and is left out of the fair rate.

## Caveats

- Two scorings stand out and were never explained before the run data was deleted: oncall-N-f0 (its checks caught 0% of planted bugs) and bookshop-A-f2 (8%, against 90% or more for every other bookshop run). Both are in the numbers above; a scoring fault in either would move N's and A's catch rates.
- F's fixes were derived from misses on these same tasks (in-sample); the gain is on the targeted
  ways. The general finding (process variants don't fix doc misses; placement does) is what
  carries over.
- One model (Sonnet), one machine, small projects, 4 reps.
- Harness incidents found and fixed during the run: cost cap, kill-by-name guard (a builder's
  `taskkill /IM python.exe` killed the harness), orphan sweep, usage start gate, scheduled-task
  cleanup, freshness and copy-location expectations.
