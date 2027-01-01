---
type: Rust Module
title: Analysis
description: Hand evaluation, nut calculation, preflop and multi-way equity, GTO combos, outs, and player statistics.
resource: https://github.com/ImperialBower/pkcore/tree/main/src/analysis
tags: [evaluation, equity, gto, player-stats]
timestamp: '2027-01-01T00:00:00Z'
---

# Overview

`analysis` is the crate's brain — everything that scores, compares, or
reasons about hands lives here.

# Hand evaluation

* `analysis::evals::Evals` — complete evaluation results: 5-card
  rankings via Cactus Kev's evaluator, 7-card Texas Hold'em analysis,
  8-or-better low qualification, and hand classifications (pair through
  straight flush).
* `analysis::the_nuts::TheNuts` — strongest possible hand given
  community cards, for both high and low analysis.
* Supporting types: `outs`, `pot_odds`, `ev`, `hand_rank`, `class`,
  and Omaha-specific evaluation in `omaha`.

# Equity

* `analysis::store::db::hup::HUPResult` — precomputed heads-up preflop
  odds. `lookup` reads the embedded chart (feature `hup-charts`); with `store`
  it can also use SQLite (path in `HUPS_DB_PATH`). See
  [HUP equity databases](/data/hup-databases.md) and the
  [suit-twin pitfall](/pitfalls/preflop-chart-suit-twins.md).
* `analysis::equity` (behind the `equity` feature) — pure-compute
  multi-way equity engine: exact enumeration plus seeded Monte Carlo,
  parallelized with rayon.

`EquityRequest::dead` holds cards known to be out of play that no seat
holds: folded hands, burn cards, an exposed card. The engine builds one
dead set from the board, the `Exact` seats and `dead`, and every path
(exact enumeration, Monte Carlo draws, range filtering) reads the reduced
deck from it. A dead card that repeats a seat or board card is
`PKError::DuplicateCard`; `Cards` is a set, so a repeat inside `dead`
counts once. The bot deciders pass an empty `dead`: a `TableSnapshot`
never carries an opponent's cards. See `docs/epics/EPIC-123_Dead_Cards.md`.

`play::game::Game::dead` is the same rule for the double-dummy street
evaluators: `DealEval::with_dead` (preflop, through the engine),
`FlopEval::with_dead` and `turn_case_evals` all skip dead cards, and
`Game::check_dead` gives `PKError::DuplicateCard` on overlap.
`Table::build_game` fills `dead` from the muck (burns and folded hands).
See `docs/defects/DEFECT_043_dead_cards_reach_only_the_turn.md`.

# GTO and ranges

* `analysis::gto` — `Combo`, `ComboPairs`, and `Twos` for range
  explosion and combo-weighted equity breakdowns; `range_equity`
  computes equities over ranges. See `examples/gto.rs` and
  [GTO combos](/gto-combos.md).
* `analysis::gto::subgame` and `analysis::gto::oracle` — a river spot as a
  JSON file, and strategies to and from another solver (feature `json`,
  EPIC-129). **Pitfall:** equilibria are not unique. Two good solvers can give
  different strategies, so do not compare strategies. Score both with
  `Solver::score`. See `tests/oracle_river.rs`. The river and turn
  trees can have raises (`BetSizings::max_raises`, `1` by default, which is none).
* `analysis::gto::river_solver::RiverSolver` — the fast river solver: one walk of
  the tree for a whole range. `Solver` walks once for each pair of hands. It is the
  check on the fast one, and the only one for the turn.
* `analysis::tabular` — textbook CFR, CFR+, Linear CFR, DCFR, Monte Carlo
  CFR (external, chance, public chance and outcome sampling) and Fictitious
  Play for the toy games in the [games module](/modules/games.md). Opt-in, feature `tabular`.
  It is the correct-and-slow reference, not a hold'em solver. See
  `examples/toy_bench.rs`, EPIC-128 and EPIC-141. **Pitfall:** a public
  outcome is not a chance branch. Two cards can show the same rank, so a game
  gives keys in `ExtensiveGame::public_outcomes`.
* `analysis::tabular::solvability` — one row for each small game: size, cost to
  solve, and hands before the solver's edge shows over luck (EPIC-140).
  **Pitfall:** the opponent who studied a little always gets 25 iterations. With a
  loose target the solver can stop there too, and has no edge to show.

# Player statistics

`player_stats` and `player_stats_store` (features `player-stats` /
`player-stats-persistence`) aggregate per-player behavior over sessions
— consumed by the exploitative decider in the
[bot module](/modules/bot.md).

# Citations

[1] [Cactus Kev's Poker Hand Evaluator](https://suffe.cool/poker/evaluator.html)
