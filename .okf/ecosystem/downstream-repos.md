---
type: Reference
title: Downstream repos
description: Sibling repositories that consume pkcore's public API and are checked by the release audit.
tags: [downstream, ecosystem, consumers]
timestamp: '2026-12-26T00:00:00Z'
---

# Consumers of pkcore

These sibling repositories depend on pkcore's public contract and are
the audit targets of the [release audit](/processes/release-audit.md):

| Repo | Role |
|---|---|
| `pkdealer` | gRPC dealer service workspace — table authority, spectator web app, and agent clients. See [ecosystem layers](/architecture/layers.md). |
| `pkpy` | Python bindings/consumers of pkcore. |
| `pknotebook` | Notebook-based analysis built on pkcore. |
| `pkgto-web` | GTO analysis web app. |
| `pktoy-kuhn` | Kuhn poker web app (EPIC-17 lineage). Was `pkkuhn-web`. |
| `pktoy-leduc` | Leduc hold'em web app: play, train a strategy, read it (EPIC-127a). Was `pkleduc-web`. |
| `pkarena0-web` | Arena web app. |
| `bowery` | `<bowery-table>`, a wasm poker table control for any web page. |
| `bower` | Book-driven repository generation and publishing. Pins pkcore and `bowery`. |

# Related sibling efforts

* `pkodds` — equity gRPC service (EPIC-41); pkcore publishes first,
  pkodds depends on the released crate.
* `pkmental` — Mental Poker spike (EPIC-79), generalizing card-game
  concerns beyond poker. Repo not yet created; the spike workspace
  (`pkcore-mp`, `tricktaking`, `mp-toy`, `pktable`) is archived at
  `docs/files/mentalpoker/` in pkcore.
* `pkkuhn-mental` — study crate: the mental-poker protocol as fill-in
  exercises over Kuhn poker. Deliberately insecure. Under EPIC-79d it is
  the test oracle for `pkkuhn`.
* `pkkuhn` — planned (EPIC-79d), not created. Adversarial play-money Kuhn:
  two-machine protocol, abort rules, scorekeeper. Play money only,
  permanently.
* `pkdocs` — not a consumer. The registry of documents that no single
  repository owns, including the EPIC numbering policy.

# Caveat

Roles above are one-line summaries; the authoritative description of
each repo lives in its own README and in the pkcore ROADMAP. Verify
before relying on details.

# Citations

[1] [ROADMAP](https://github.com/ImperialBower/pkcore/blob/main/ROADMAP.md)
