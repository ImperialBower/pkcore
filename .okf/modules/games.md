---
type: Rust Module
title: Games
description: Variant definitions — GameType, BettingStructure, GameFamily, streets, game phases, and the Kuhn, Leduc and ladder toy games.
resource: https://github.com/ImperialBower/pkcore/tree/main/src/games
tags: [variants, holdem, omaha, stud, razz, kuhn, leduc]
timestamp: '2027-01-01T00:00:00Z'
---

# Overview

`games` defines *what game is being played*, independent of the table
mechanics in the [casino module](/modules/casino.md):

* `GameType` — which variant (NLHE, Limit Hold'em, PLO, Stud Hi,
  Razz). `GameType` and `GamePhase` implement `Serialize`/`Deserialize`
  so transport layers can carry them.
* `BettingStructure` — no-limit, pot-limit, fixed-limit.
* `GameFamily` — groups variants sharing dealing structure
  (board games vs stud games).
* Street/phase progression per variant.

# Toy games

Three small games are here for solver work. They are not table variants, and
`GameType` does not list them.

* `kuhn` — Kuhn poker: 3 cards, 12 information sets, a closed-form equilibrium.
* `leduc` — Leduc hold'em: 6 cards, 2 rounds, 288 information sets.
  `LeducRules::southey()` is the published game. `LeducRules::half_bet()` is
  the one `noambrown/poker_solver` solves.
* `ladder` — a game whose rules are dials: ranks, copies, board card, bets and
  raise cap. Kuhn and Leduc are two settings of it. It deals by rank, so it has
  fewer states than `leduc` and the same information sets.

`measure` has two exact measures of any of them: `GameSize` counts a game, and
`Matchup` plays one strategy against another. `examples/variant_ladder.rs` joins
them with the cost to solve, from the [analysis module](/modules/analysis.md)
(EPIC-140). **Pitfall:** `Matchup::spread` leaves out the part of a result that
comes from the seat.

All three implement `ExtensiveGame` (`games::extensive`). `BestResponse` works on
any game behind that trait. `NashGap` carries both meanings of
"exploitability": `nash_conv` is the sum, `exploitability` is half of it.
`ProfileValue` says what a profile earns when both players follow it, and what
each action is worth at one information set.
Other programs may count 936 Leduc information sets, because they tell the
suits apart. EPIC-127 has the details.

# Variant status

The variant engine was built out under EPIC-29 (foundation) with Limit
Hold'em (EPIC-30), Pot-Limit Omaha (EPIC-31), and Razz (EPIC-33)
completed; Stud Hi (EPIC-32) and web variant selection (EPIC-34) are
tracked in `docs/`. See [EPIC workflow](/processes/epic-workflow.md)
for how those documents are organized. PLO's evaluation rule is
captured in [PLO rules](/plo-rules.md).

# Related

The `play` module hosts interactive-play flows built on these
definitions, and bot profile YAML in `data/bots/` is organized per
variant — see the [bot module](/modules/bot.md) and
[bot profiles](/data/bot-profiles.md).
