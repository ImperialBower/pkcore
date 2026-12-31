---
type: Process
title: EPIC workflow
description: Feature work is designed in numbered EPIC documents under docs/epics/, with companion forms for defects, analyses, and tutorials.
tags: [planning, epics, documentation]
timestamp: '2026-12-31T00:00:00Z'
---

# The convention

All substantial work starts as a numbered design document:

* `docs/epics/EPIC-NN_<Name>.md` — the house-style spec: Context, a
  Status table, Design sketches, phased Work Items, and a
  Verification block.
* Numbers are shared across repositories. Claim one in pkdocs
  [`reference/epic-numbering.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/epic-numbering.md)
  first.
* Finished epics get a `-CLOSED` suffix appended to the filename.
* Companion forms live in `docs/`: `defects/DEFECT_<NNN>_<slug>.md` (diagnosed
  bugs), `defects/RCA_<NNN>_<slug>.md` (why a bug was made and not caught),
  `ANALYSIS_<topic>.md` (deep dives), `TUTORIAL_*.md`, and `SIDEQUEST` docs.

# Supporting files

| File | Role |
|---|---|
| `ROADMAP.md` | Long-term vision across the whole ecosystem — read first for any service/agent/observability work. |
| `docs/BACKLOG.md` | Current inventory of outstanding work. |
| `docs/TECHNICAL_DEBT.md` | Tracked debt items. |
| `CHANGELOG.md` | Release history. |
| `docs/DIARY.md` | Running development diary. |

# Why it matters for agents

The EPIC corpus is the project's institutional memory — status tables
say what is actually done (not what was planned), and defect reports
capture betting-logic subtleties that are easy to re-break (distilled
in the [pitfalls group](/pitfalls/index.md)). Cite them rather than
re-deriving. Related: [testing conventions](/processes/testing-conventions.md).
