# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.31.0] - 2027-01-01

The solvability ladder
([EPIC-140](docs/epics/EPIC-140_The_Solvability_Ladder.md)). It compares small
poker games, one rule at a time. The first table is in
[`EPIC-140_RESULTS`](docs/EPIC-140_RESULTS.md).

### Added

- **A poker game whose rules are dials**, `games::ladder::LadderGame`. Set the
  ranks, the copies of each rank, the board card, the bet sizes and the raise cap.
  Kuhn and Leduc are two settings of it, and tests check that they have the same
  size and the same value as `KuhnGame` and `LeducGame`.
- **Two exact measures of any small game**, in `games::measure`. `GameSize` counts
  it, and stops at a limit. `Matchup` plays one strategy against another in both
  seats, and says how many hands it takes before the edge is clear of luck.
- **One row that joins them**, `analysis::tabular::solvability::Solvability`, with
  the cost to solve and a label such as `C6-H2`. It is in the opt-in `tabular`
  feature.
- **`PKError::StateLimitReached`**, for a game with more states than the caller
  allowed.
- **The `variant_ladder` example** prints the tables.

## [0.30.0] - 2027-01-01

### Added

- **The sampling solvers show their regrets.** `ChanceSampling`,
  `PublicChanceSampling`, `ExternalSampling` and `OutcomeSampling` have `table()`,
  as `Cfr` has. Before, only their average strategy was public, so a page could not
  show that one sampled step is noisy but right on average. Tests check that on
  Kuhn for each solver. All of it is in the opt-in `tabular` feature
  ([EPIC-141](docs/epics/EPIC-141_The_Sampling_Family.md)).

### Fixed

Faults in `Pluribus::try_from(&Table)`
([DEFECT_078](docs/defects/DEFECT_078_pluribus_export_joins_hands.md)):

- **A table that played more than one hand exports its latest hand.** Before, it
  joined the cards of all the hands and gave `TooManyCards`.
- **The small blind comes first, as the format says.** Before, seat 0 always came
  first, so names, cards and winnings were on the wrong players when the button
  was not on the last seat.
- **Winnings are for that hand only.** They were the stack less 10,000, which is
  wrong when a player did not start the hand with 10,000 chips.
- **A table whose latest hand was aborted gives `NotEnoughCards`.** Before, it
  exported the aborted hand.

Fault in `Streets::from_event_log` and `from_event_log_with_seat_ids`
([DEFECT_079](docs/defects/DEFECT_079_streets_join_hands.md)):

- **A log with more than one hand gives the streets of the latest hand.** Before,
  the actions of all the hands came out as one hand. A log of one hand gives the
  same result as before. A hand that was aborted gives no streets.

## [0.29.1] - 2027-01-01

No change to the library code or the public API.

### Changed

- **Newer GitHub Actions in CI.** All `codeql-action` steps now use one version,
  and Dependabot updates them as one group, so they cannot drift apart.

## [0.29.0] - 2026-12-31

The sampling family
([EPIC-141](docs/epics/EPIC-141_The_Sampling_Family.md)). All of it is in the
opt-in `tabular` feature, except the two items in `games::extensive`.

### Added

- **Three sampling solvers for the toy games**, next to `ExternalSampling`:
  `ChanceSampling` (one deal, every action), `PublicChanceSampling` (one board,
  every hand) and `OutcomeSampling` (one played hand). Tests make every possible
  draw and prove that each one does the same as vanilla CFR on average.
- `ExtensiveGame::public_outcomes`: a game can say what everyone sees of a deal.
  The default is a private deal, so games written before still work. Leduc gives
  the rank of the public card.
- `TabularSolver::public_states_visited` and
  `ConvergencePoint::public_states_visited`: a second cost unit.
- `Traced::trace_iteration` and `WalkTrace`: what one iteration entered, for a
  page that draws it. `GamePath::state` plays a path to its state.
- `Convergence::at_states` and `at_public_states` compare solvers at equal work.
- `toy_bench`: `--algo cs`, `pcs` and `os`, and `--by states` or `public`.

### Changed

- **Breaking, `tabular` only:** `TabularSolver` has one more required method, and
  `ConvergencePoint` has one more public field. The numbers of `Cfr`,
  `ExternalSampling` and `FictitiousPlay` do not change.

## [0.28.4] - 2026-12-31

### Fixed

Sixteen faults in the table engine
([DEFECT_073](docs/defects/DEFECT_073_table_engine_sweep.md)):

- **A hand starts when the ante takes the last chip of a blind**, or of the seat
  that owes the bring-in. That seat posts 0 and is all-in for the antes. Before,
  the hand failed with `InsufficientChips`.
- **`Table::from_seats` gives Limit Hold'em real bet sizes:** one and two big
  blinds. They were 0, so a raise of nothing was legal.
- **Eight-handed Razz names the winning hand** when 7th street is a shared card.
- **`Dealer` refuses `Ready` from any seat during a hand** (`HandInProgress`). A
  folded seat could come back into the hand. `start_hand` still deals in every
  seat with chips.
- **`Dealer::start_hand` refuses Stud and Razz** (`InvalidAction`). It dealt them a
  flop. Use `PokerSession`.
- **Stud and Razz ask the right player first.** On 4th street and later, equal
  boards go to the first seat left of the button, not the lowest seat number. A
  higher pair beats a higher side card: 2-2-A acted before K-K-3.
- **Razz ignores suits for the bring-in.** A tie goes to the first seat left of
  the button. Stud still uses the lowest suit.
- `act_all_in` returns the chips committed when a raise cap turns it into a call.
- A refused `bring_it_in` or `deal_card_to_seat` changes nothing.
- `restore` reads the version first, so an old snapshot gives `SnapshotVersion`,
  not `SnapshotCorrupt`.
- `PlayerState` `Ord` agrees with `Eq`: states with one amount are sorted by
  variant.
- `Seats::reset_state_in_hand` leaves all-in seats all-in.
- `next_occupied_seat_after(start, 0)` gives `start` and does not panic.

Seven faults in ranges and the solver
([DEFECT_074](docs/defects/DEFECT_074_solver_range_sweep.md)):

- **`42` has hands.** `42`, `43+`, `K2s+`, `Q2s+`, `J2s+`, `32s+` and their other
  forms parsed but gave no hands. `32+` is now all connectors, like `43+`.
- **`QJ+` gives `QJ`, `KQ` and `AK`.** It gave A-J in place of A-K.
- **All dash ranges work**, such as `K9s-K6s` and `97s-64s`. They gave no hands.
  Ends that do not match (`AKs-QJo`) are now an `InvalidRangeIndex` error.
- **The solver gives no strategy to a hand that holds a board card.** Before, it
  was uniform, and it changed the averages in `WeightedCombos::after_action`.
  Old `SolverCache` entries miss.
- `BetSize` sorts by size: 1/3 comes before 1/2.
- Loading a `BetSize` with a zero denominator, or an `ActionFrequencies` that is
  not a probability distribution, is an error.

Ten faults in odds, stats and stores
([DEFECT_075](docs/defects/DEFECT_075_odds_stats_sweep.md)):

- **Sampled odds are right with two or more range seats**, and with a random seat
  before a range seat. `AA,QQ` against `AA` gave 48% ties in place of 14%. Seeded
  results change for these requests.
- **Player stats:** a preflop all-in over the bet is a raise. A check-raise counts
  once per street, and an all-in can be one. A 4-bet count is never more than its
  chances. A player who did not act had no chance to raise. PFR counts every
  preflop raise, once per hand. It counted only the open raise before.
- A cut-off `bcm.zst` is an error, not a smaller map.
- `SevenFiveBCM::insert` gives `Ok(false)` for a record that is there.
- `HUPResult::read_db` and `check_db` report a database they cannot read, and
  `db_is_valid` gives `false`.
- `Pluribus::from_str` refuses a damaged line, and `read_in_log` reports a file it
  cannot read (`InvalidIO`).

Eight faults in the bot layer
([DEFECT_076](docs/defects/DEFECT_076_bot_sweep.md)):

- **A bad token in `open_raise` opens nothing.** It opened every hand before.
- **A bot file with a broken range does not load.** `RangeStrategy` and
  `WeightedRange` check their ranges. Before, the typo gave an opponent any hand.
- `ExploitativeDecider` applies its adjustment once, not twice.
- A bot with a strong hand calls when a rule does not let it raise. It went all-in.
- The trainer stays in its limits, and `lambda: 0` counts as 1.
- A PokerBench card string that is not ASCII is an error, not a panic.
- `Terminal::receive_range` reads the input, and `RandomOrdering` can give `Greater`.

Nine faults in the card kernel
([DEFECT_077](docs/defects/DEFECT_077_card_sweep.md)):

- A damaged `Two` is an error when it loads. It was two blank cards.
- A `Five` with the same card twice is an error when it loads.
- `SortedHeadsUp` is an error when it loads with the lower hand first, or with one
  card in both hands.
- `Six` and `Seven` give no Razz rank to a hand with the same card twice.
- `Boxes::are_unique` ignores empty slots. `Boxes::box_up_horizontal` gives
  `Misaligned` when a card is left over.
- `UNIQUE_PER_CARD_2_CARD_HANDS` is 51, not 198.
- `Rank::rank_bit_flags_pretty_format` shows bits.
- `Cards::as_chunks(0)` and `Cards::by_x(0)` do not panic.

### Removed

- The `regex` dependency. Nothing uses it now.

## [0.28.3] - 2026-12-31

### Changed

- **The count of 47,008 different preflop matchups now runs with the normal
  tests, so it also runs in CI.** `distinct__count` was ignored as slow, but
  takes about 13 seconds in a debug build. It fails if the suit-twin rule is
  wrong again. This closes the last open action of
  [RCA_072](docs/defects/RCA_072_preflop_chart_wrong_rows.md#prevention).

## [0.28.2] - 2026-12-31

### Security

- The standalone `perf/` crate now locks `smallvec` 1.16.7. It was on 1.16.6,
  which Aikido flags as AIKIDO-2026-547362 and AIKIDO-2026-594894 (both medium).

## [0.28.1] - 2026-12-31

### Added

- **`make audit-hups` checks the heads-up preflop chart.** It counts all matchups
  again in about a minute, with its own hand ranker and no pkcore code, and fails
  if a row is wrong or missing. `OLD=<file>` also checks that only wrong rows
  changed ([RCA_072](docs/defects/RCA_072_preflop_chart_wrong_rows.md)). A test
  fails if `generated/hups.bin` changes, until the audit has passed and its new
  checksum is in the test.

### Fixed

- **A `Bard` no longer says that it holds a blank card.** `contains(&Card::BLANK)`
  and `contains_blank` were always true, so `is_dealt` was always false. A `Bard`
  has no bit for a blank card, so the first two are now always false and
  `is_dealt` is always true, also when it is empty, as for `Cards`. `contains` is
  also false now for a card with frequency bits, as `to_vec` never gives one
  ([DEFECT_071](docs/defects/DEFECT_071_bard_always_holds_a_blank.md)).
- **The `preflop` example saves the suit twins of a matchup.** It looked for each
  twin, but then saved the first matchup again, so the database got one row.
- **The heads-up preflop chart gives the right odds.** 39,395 of its 812,175 rows
  were wrong: it said that A♠ 9♠ loses to A♥ 5♠. Every row is now checked
  against an exact count. This changes `HUPResult::lookup`,
  `SortedHeadsUp::hup_result`, `Versus::hups_at_deal` and the bots with
  `preflop_charts: hup`. The bots' starting-hand order also comes from the
  chart, so all bots that use it can play a little differently
  ([DEFECT_072](docs/defects/DEFECT_072_preflop_chart_wrong_rows.md)).
- **`shifts` gives only the same matchup in other suits, and all of them.** On
  `Masked`, `SortedHeadsUp` and `HUPResult`, some shifts were another matchup and
  some were missing. This was the cause of the wrong chart.
- **`Masked::distinct_from_csv` gives all 47,008 different matchups, one time
  each.** The file it reads, `data/csv/shus/distinct_masked_shus.csv`, missed 3,003
  of them. `examples/export_distinct_shus.rs` makes the file.
- **`data/sample_hups.db` has the right odds.** 99 of its 3,506 rows were wrong. A
  test now compares it with the chart.

### Removed

- Five old, unused databases in `data/` with wrong rows: `hups.db`, `last_hups.db`,
  `clean_hups.db`, `old_clean_hups.db` and `dhups.db`. `generated/hups.db` has all
  their matchups. They were not in the published crate.

## [0.28.0] - 2026-12-30

### Added

- **`RiverSolver`, a fast solver for the river.** It walks the tree once for a
  whole range, not once for each pair of hands. On the seven recorded spots it is
  about 55 to 5,800 times faster than `Solver`, and takes at most 1.2 times the
  seconds of `poker_solver` ([results](docs/EPIC-129_RESULTS.md)). It gives the
  same `SolverResult`, on the same tree, so `Solver::score` can check it.
  `Solver` is unchanged, and is still the one for the turn (D-13 and D-14 in
  [GOALS.md](docs/epics/GOALS.md)).
- **`Solver::compare`** compares any strategy on the solver's tree with another
  solver's. `Solver::agreement` is the same, for the solver's own strategy.
- **The river and turn solvers can have raises.** Set the most bets and raises on
  one street with `BetSizings::with_max_raises`. The first bet counts as one, as in
  `poker_solver`, so the default of `1` has no raises. The raise sizes are the bet
  sizes of the street, each a part of the pot after the call, and capped at the
  chips left. There is no minimum raise. The tree grows fast with this number
  (D-12 and D-17 in [GOALS.md](docs/epics/GOALS.md)).
- **`Subgame::to_solver_config` takes any `max_raises`**, also the default of 1000.
  It refuses a raise that is not a whole number of chips.
- **Two more recorded river spots**, with one raise and with three. pkcore and
  `poker_solver` agree on them ([results](docs/EPIC-129_RESULTS.md)).
- **`make oracle-river` shows how fast each solver is.** Each row has the
  seconds that `Solver`, `RiverSolver` and `poker_solver` iterate to get to 0.5% of
  the pot (D-11, D-13). Set-up and exploitability checks are not counted.

- **`card_at` works on every `Pile`.** It panicked on 11 types, such as `Two`,
  `Five` and `Board`. `Six` and `Seven` also have `clean` now. See them all with
  `cargo run --example pile` (D-15).

### Changed

- **Breaking: `Pile` is split, and has no method that panics because the type
  cannot do it.** `add` is now in `PileAdd`, `swap` in `PileSwap`, and `the_nuts`
  and `evals` in `PileNuts`. A type has one of these only if it can do the job, so
  `add` on a `Five` no longer compiles. Before, it panicked. `use
  pkcore::prelude::*` has all of them. With `use pkcore::Pile`, add the trait you
  need. If you implement `Pile`, move these methods to the new traits; `card_at`
  is now provided (D-16).
- **Breaking: `Unsupported::Raises` is gone.** pkcore no longer refuses raises.
- **Breaking: `BetSizings` has a new public field, `max_raises`** (default
  `1`). Code that builds the struct by name must add it. `BetSizings::new` and
  `uniform` are unchanged.
- `SolverCache` entries from before this version miss once and are solved again.
- **The two diaries and the old e-book are in `docs/`** (D-9). `make diary-links`
  follows them. `DIARY_LINKED.md` no longer ships in the published crate.

### Fixed

- **`Pile::clean` keeps the cards on `Bard`, `StartingHands` and `BoxedCards`.**
  `Bard` lost its 23 highest cards, and the other two came back empty or blank
  ([DEFECT_070](docs/defects/DEFECT_070_clean_loses_cards.md)).
- **`SECURITY.md` names the current version.** It still said `0.15.x`. The new
  `make check-docs` fails if it does not match `Cargo.toml`. CI and `make ayce`
  run it (D-10).

## [0.27.3] - 2026-12-29

### Changed

- **The test that a river spot refuses raises now asks for `max_raises: 3`, not
  `2`.** This makes room for one bet and one raise (D-12 in
  [GOALS.md](docs/epics/GOALS.md)). The behaviour is the same as before: `2` is
  still refused until that work lands.
- **The README starts with things to try.** The two toy pages (Kuhn and Leduc)
  and the two solver commands are now near the top.

## [0.27.2] - 2026-12-29

### Fixed

- **`Table::act` takes the ante once per hand in Stud and Razz.** Every call
  took it again, because `act` looked for a small blind, which these games do
  not have
  ([DEFECT_067](docs/defects/DEFECT_067_act_takes_the_ante_again.md)).
- **An aborted hand no longer makes a player skip the big blind.** After a
  failed `Dealer::start_hand`, or after `abort_hand`, the player who got the big
  blind back still owes it, and `button_up` now leaves it there
  ([DEFECT_068](docs/defects/DEFECT_068_aborted_hand_skips_a_big_blind.md)).
- **`Solver::new_weighted` takes weights of any size.** Very small or very large
  weights gave an exploitability of `NaN` or `0`. If the hands that can be dealt
  together have too little weight to compare, it now returns
  `SolverError::Range`
  ([DEFECT_069](docs/defects/DEFECT_069_extreme_weights_break_the_solver.md)).
- **`make oracle-record` keeps the old recording if the run fails.** It deleted
  the old file first.
- **The docs of `Subgame::max_raises` say that `0` acts like `1`**, as in
  `poker_solver`. The behaviour is the same as before.

## [0.27.1] - 2026-12-27

### Fixed

- **Recorded hands keep the right positions when a chair is empty.** This
  changes `StatsRegistry` counts by position and
  `HandCollection::hands_by_position`. With the button on an empty chair, no
  player had a position. The player before that chair now has the button
  position. With a dead small blind, the positions moved by one. The player who
  posts the big blind now has `BB`, and nobody has `SB`. The bots got the same
  fixes in `0.26.2` and `0.26.3`
  ([DEFECT_066](docs/defects/DEFECT_066_recorded_hands_lose_positions.md)).
- **`StatsRegistry::ingest_hand` does not guess a missing button.** It used
  seat 0. A hand with no recorded button now adds no counts by position.

## [0.27.0] - 2026-12-26

### Added

- **`games::extensive::ProfileValue` says what a strategy is worth.** `of`
  gives each player's expected payoff when both follow a `TabularProfile`.
  `actions` gives the value of each legal action at one information set, or
  `None` if chance and the opponent never lead there. Both work for any
  `ExtensiveGame`. Before, only the best reply to a profile had a public value.
  The first user is the math page of
  [pktoy-kuhn](https://github.com/ImperialBower/pktoy-kuhn).

### Changed

- **The `Four::omaha_high` deprecation says what to use instead.** The compiler
  warning now names `OmahaHigh::eval` and the version. Clippy 1.101 asks for
  the version.

### Fixed

- **The Kuhn docs give the right size of the game.** It has 30 terminal nodes.
  The docs said 12, which is the number of information sets.

## [0.26.3] - 2026-12-26

Two bot fixes. No public API changed, but bots play differently.

### Fixed

- **Omaha bots value their hands correctly after the flop.** `RuleBasedDecider`
  now uses two hole cards and three board cards. Before, it used any five cards
  on the flop, and had no hand value at all on the turn and river
  ([DEFECT_064](docs/defects/DEFECT_064_omaha_bots_after_the_flop.md)).
- **A dead small blind no longer shifts bot positions.** The player who posts
  the big blind now has the `BB` position, and the villain ranges follow.
  `TableSnapshot::seat_count` counts the empty small-blind chair, so five
  players use the six-handed charts. When that count is a size with no charts
  (7, 8 or 10), `position()` is `None` and bots play their flat strategy
  ([DEFECT_065](docs/defects/DEFECT_065_dead_small_blind_shifts_positions.md)).

## [0.26.2] - 2026-12-26

Three fixes to hands and bots. No public API changed, but play does.

### Fixed

- **`Dealer::start_hand` leaves out players with no chips.** They got cards and
  could owe a blind. They now lose the seat when the next hand starts, as in
  `SimTable`; seat them again to rebuy. A start that fails now gives the blinds
  back and returns the button
  ([DEFECT_061](docs/defects/DEFECT_061_dealer_deals_in_a_broke_player.md)).
- **Bots know their position when the button is on an empty chair.** The player
  before that chair now has the button position. Before,
  `TableSnapshot::position` was `None` for every seat
  ([DEFECT_062](docs/defects/DEFECT_062_dead_button_hides_every_position.md)).
- **Omaha bots value their starting hands.** `RangeStrategy` now uses the best
  two of the four cards. Before, every hand had frequency 0. In hold'em, a
  hand that two range entries cover (`AA:0.3, QQ+`) now always gets the highest
  frequency; before, it got one of them at random
  ([DEFECT_063](docs/defects/DEFECT_063_omaha_bots_value_every_hand_at_zero.md)).

### Changed

- **The EPIC numbering policy moved to pkdocs.** `ROADMAP.md` now links to
  [`reference/epic-numbering.md`](https://github.com/ImperialBower/pkdocs/blob/main/reference/epic-numbering.md),
  because the numbers are shared by several repositories. The roadmap also no
  longer says that EPIC-20 to EPIC-24 are not started, and it lists the toy-game
  repos, bowery, bower and pkdocs.

## [0.26.1] - 2026-12-24

Four wrong answers fixed. No public API changed, but results do.

### Fixed

- **A draw has a value in `Ev`.** A split pot pays half of `pot - call`; `Ev`
  counted it as zero. `is_positive`, `as_chips` and `numerator` change when
  there are draws and the pot is not equal to the call. The `PotOdds` docs now
  say to count half of the draws as equity
  ([DEFECT_057](docs/defects/DEFECT_057_a_draw_counts_as_zero_ev.md)).
- **`EightOrBetter::from(Five)` knows all 56 lows.** It returned `NoLow` for 50
  of them and the wrong name for 7-5-4-3-A
  ([DEFECT_058](docs/defects/DEFECT_058_eight_or_better_misses_most_lows.md)).
- **`Versus::combined_odds_at_turn` uses the turn card.** It returned flop
  odds, and so did `RangeEquity` on a turn board. With no turn card it now
  returns zero outcomes
  ([DEFECT_059](docs/defects/DEFECT_059_turn_odds_ignore_the_turn_card.md)).
- **`Table::act()` posts blinds in every hand,** not only in the first
  ([DEFECT_060](docs/defects/DEFECT_060_act_posts_blinds_only_once.md)).

## [0.26.0] - 2026-12-24

[EPIC-127](docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md): Leduc poker and
one trait for toy games. [EPIC-128](docs/epics/EPIC-128_The_Algorithm_Bench.md),
textbook solvers over that trait.
[EPIC-129](docs/epics/EPIC-129_The_River_Oracle.md): the hold'em river solver
agrees with another solver on five spots, and its early stop works, which
changes what a default solve returns.

### Added

- **`games::extensive`: one trait for small two-player games.**
  `ExtensiveGame` describes a game as states, chance outcomes, actions,
  information sets and payoffs. `TabularProfile` is a strategy for such a game.
  `BestResponse` finds the exact best reply to a profile in any of them. It
  returns an error for a missing information set, and for a game without
  perfect recall. It does not guess.
- **`NashGap` names both conventions for "exploitability".** `nash_conv` is the
  sum, which `KuhnCfr::exploitability` returns. `exploitability` is half of it,
  which the hold'em solver reports.
- **`games::leduc`: Leduc hold'em.** `LeducRules::southey()` is the published
  game (bets 2 and 4). `LeducRules::half_bet()` is the one
  `noambrown/poker_solver` solves (bets 1 and 2).
- `KuhnGame` and `KuhnNode`: Kuhn poker behind the trait.
  `From<&KuhnStrategy> for TabularProfile<KuhnInfoSet>`. `Ord` and `PartialOrd`
  on `KuhnAction`, `KuhnHistory` and `KuhnInfoSet`.
- `examples/leduc_tree.rs`: the rules, the size of the game, and how far random
  play is from equilibrium.
- **`analysis::tabular`, behind the new opt-in `tabular` feature: textbook
  solvers for any toy game.** `Cfr` runs vanilla CFR, CFR+, Linear CFR and DCFR, with
  simultaneous or alternating updates. All states of an information set see the
  same strategy in one walk, which the hold'em `Solver` and `KuhnCfr` do not
  do. `Convergence::table` measures a solver at fixed points, and
  `Convergence::until` stops at a target. `tabular` is in `full`, not in
  `default`.
- **`ExternalSampling` and `FictitiousPlay`, in the same module.** The first is
  Monte Carlo CFR with a seed, so a run can be repeated. The second is
  Fictitious Play with a reach-weighted average, in plain, linear and optimistic
  forms.
- `CfrVariant::linear()`: Linear CFR as DCFR with every exponent at 1.
- `examples/toy_bench.rs`: a convergence table for Kuhn and Leduc. `--oracle`
  adds the numbers of `noambrown/poker_solver`. Both CFR+ rows equal them to
  six digits on Kuhn.

- **`analysis::gto::subgame`: a river spot as a JSON file** (feature `json`).
  `Subgame` reads and writes the format of `noambrown/poker_solver`. It keeps
  keys it does not know. `to_solver_config` refuses a spot that pkcore cannot
  build, and names the reason.
- **`analysis::gto::oracle`: strategies to and from another solver** (feature
  `json`). `Solver::export_profile`, `import_profile` and `agreement`.
- **`Solver::score` measures any strategy with pkcore's best response**, also one
  that pkcore did not make. `tests/oracle_river.rs` scores five strategies of
  `noambrown/poker_solver` and gets that program's own numbers
  ([results](docs/EPIC-129_RESULTS.md)).
- `make oracle-river` runs that check live, against a local checkout of the other
  solver (`ORACLE_SRC`). `make oracle-record` writes new recordings. No other
  target needs the checkout.
- **`WeightedHands` and `Solver::new_weighted`: exact hands with weights.** It
  returns an error for an empty range, where `Solver::new` does not.
- `BetSizings::all_in` and `with_all_in`: also offer the whole stack.
- **`SolverResult::exploitability_fraction(pot)`**: the result as a share of the
  pot, so spots of different sizes compare
  ([EPIC-129](docs/epics/EPIC-129_The_River_Oracle.md), items 3c and 3d).

### Changed

- **`Solver::solve` stops when it meets `target_exploitability`.** The field was
  documented as an early stop and never read. The default target is `0.1` chips
  per hand, so a default solve may now stop before `max_iterations`, with a
  smaller `SolverResult::iterations`. To get the old behaviour, call
  `.with_target_exploitability(0.0)`. The field's comment gave the wrong unit
  (chips per 100 hands).
- **Breaking: `SolverConfig` has a new public field, `check_every`** (default
  `25`, set with `with_check_every`). Code that builds the struct by name must
  add it. `SolverConfig::new` is unchanged.
- **Breaking: `BetSizings` has a new public field, `all_in`** (default `false`).
  `BetSizings::new` and `uniform` are unchanged. The enums `Action` and
  `SolverError` have new cases: `AllIn`, `Range` and `Profile`.
- The docs of `SolverConfig::hero_range` and `villain_range` were swapped. Hero is
  out of position and acts first. The code did not change.
- `SolverCache` entries from before this version miss once and are solved again.

## [0.25.4] - 2026-12-23

### Fixed

- **A `Game` with the same card twice is refused, not scored.** A card in two
  hands, or in a hand and on the board, gave odds for a deal that cannot
  happen. `Game::check_dead` now finds these repeats as well as repeated `dead`
  cards. `Game::street_equities`, `turn_eval` and `river_case_eval`, and the
  `FlopEval`, `TurnEval` and `RiverEval` conversions, return
  `PKError::DuplicateCard`. The river paths had no check before.
  `Game::turn_the_nuts` returns an empty `TheNuts` for such a game, and
  `Versus::combined_odds_at_flop` and `combined_odds_at_turn` skip it.
  `turn_case_evals` and `turn_calculations` cannot fail, so they still do not
  check. How a table pays its pots does not change. See
  [`DEFECT_056`](docs/defects/DEFECT_056_repeated_card_in_a_game.md).

## [0.25.3] - 2026-12-23

CI only. No library change.

### Changed

- **One security workflow instead of two.** `security.yaml` already ran
  everything `audit.yml` did (`cargo deny check advisories`), plus the secrets
  scan and `cargo audit`. It now runs on pushes to `main`, on pull requests, and
  daily, so each event gets one run. A branch with no open PR is no longer
  scanned. The job is now named `SecurityAudit`, the check the ruleset on `main`
  requires. The README badge points to `security.yaml`.

### Removed

- `.github/workflows/audit.yml`.

## [0.25.2] - 2026-12-23

Docs, help text, dev targets and one error hint. No library change. The findings are in
[`docs/PLASTIC_AUDIT.md`](docs/PLASTIC_AUDIT.md).

### Added

- README: a "Use it" section (install line, a short tested example, what `full`
  adds) and the prerequisites: rustup, `make` and the pinned Rust version.
- `make help` lists the nine `perf-*` targets.

### Changed

- README Setup teaches the `Makefile`. It taught `cargo make`, whose config file
  is gone, so the command ran cargo-make's built-in tasks instead of the listed
  ones.
- The README and `make help` say that `make ayce`, the default target, needs a
  private `folkengine/dkskills` checkout. `make help` also says that
  `make watch` tests the default features only.
- `make ayce` fails on a rustdoc warning, such as a broken doc link, as CI's Doc
  job does. `make docs` alone stays lenient.
- `make install-tools` also installs cargo-nextest and cargo-audit.
  `make doctor` also checks for betterleaks and cargo-audit.
- The gRPC guides in `docs/features/` are marked as retired.

### Fixed

- The README commands for `gto`, `bot_selfplay`, `interactive_play` and
  `replay_play` failed as written: a missing `--example` or missing features.
  The same goes for the run lines in eight example headers, and for the usage
  hint that `yaml_audit` prints.
- The README `calc` example dealt 5♦ twice, so it showed the full house winning.
  It now uses the real board (5♠ turn, 8♠ river), with fresh output: quads win.
- README: only `HUPResult::open_connection` and the `preflop` example read
  `HUPS_DB_PATH`, and `preflop` also needs `DISTINCT_KEY_PATH`. `.env_EXAMPLE`
  says that nothing loads it.

## [0.25.1] - 2026-12-19

### Fixed

- **A failed hand start no longer keeps the blinds it posted**
  ([DEFECT_054](docs/defects/DEFECT_054_failed_hand_start_keeps_the_blinds.md)).
  When `PokerSession::start_hand`, `start_hand_with` or
  `start_hand_with_deck` failed after a forced bet was posted (for example,
  a big-blind seat with no chips), the posted chips stayed in. A retry then
  posted the small blind again. Now the session aborts the hand and hands
  back every chip. `hand_number`, `shuffled_deck_str` and any pending
  blinds do not change. The log keeps the abort, and the ontology declares
  those events as `emits-on-error`.
- **A refused `end_hand` no longer writes `EndHand` to the log**
  ([DEFECT_055](docs/defects/DEFECT_055_refused_end_hand_writes_the_log.md)).
  `Table::end_hand` (and so `PokerSession::end_hand`) logged `EndHand`
  before it found the hand was not over. Now it refuses with
  `ActionIsntFinished` and changes nothing. This is the same class of bug
  as DEFECT_053.

### Changed

- The `PokerSession` test module is now named `casino__session_tests`, as
  the house test-naming rule asks. Tests only; no API change.

## [0.25.0] - 2026-12-19

### Added

- **`PKError::HandInProgress`.** `PokerSession::start_hand`,
  `start_hand_with` and `start_hand_with_deck` return it when a hand is
  already in progress. Call `end_hand` or `abort_hand` first. The case is
  added last, so the numbers of the other cases do not change in binary
  formats. `PKError` is `#[non_exhaustive]`, so no downstream `match`
  breaks.
- **`PokerSession::advance_button`** (EPIC-124a, 1c). Moves the button
  between hands under TDA 2024 Rule 32, as `Table::button_up` does, and logs
  `MoveButton`. It returns `HandInProgress` during a hand. Use it in place
  of `session.table.button_up()`, which writes the table from outside the
  session; never call both for one hand. pkcore's own tests and examples
  now use it. The ontology adds `TR-advance_button` and retires OB-6, the
  obligation that told shells to call `button_up` by hand.

### Removed

- **Breaking: 18 `TableAction` cases that pkcore never logged**
  (EPIC-124a, Phase 3): `Pause`, `SetButton`, `ForcedBets`, `ForcedBet`,
  `ForceDealt`, `SplitPots`, `MainPot`, `SidePot`, `SplitPot`,
  `TakeBoardCards`, `ClosesTheAction`, `Showdown`, `PlayerMucksCards`,
  `PlayerLosesSidePot`, `PlayerLosesMainPot`, `InvalidSeatNumber`,
  `InvalidAction`, `InvalidPlayerAction`. `TableAction` goes from 58 cases
  to 40, and every case left is one pkcore logs. `TableAction` no longer
  implements `Default`: the default was `Pause`, and a log entry has no
  sensible default. Delete match arms that name these cases; they never ran.
  What each downstream repo must change:
  [DOWNSTREAM_MIGRATION_0.25.0](docs/releases/DOWNSTREAM_MIGRATION_0.25.0.md).

### Changed (breaking)

- **`PKError::TableActionOutOfOrder { seat, attempted }`** (EPIC-124a, 3b).
  It carried a `TableAction::InvalidPlayerAction(seat, attempted)`, a case
  that is now removed; it now holds the two fields itself. The `Display`
  text is the same as before.
- **`SNAPSHOT_VERSION` is `2`** (EPIC-124a, 3c). A version-1 snapshot can
  hold an event-log case this build no longer has, so `Table::restore` and
  `PokerSession::restore` refuse it with `PKError::SnapshotVersion`.

### Fixed

- **A second start during a hand no longer swaps the live deck.** Before,
  `start_hand_with` reshuffled the deck in play and `start_hand_with_deck`
  replaced it, and only then did the call fail, with `InsufficientChips`.
  The hand stayed in progress with a 52-card deck that held cards already
  dealt. Now the call is refused with `HandInProgress` before anything
  changes. When a short deck is passed during a hand, the error is now
  `HandInProgress`, not `InvalidCardCount`. See
  [DEFECT_052](docs/defects/DEFECT_052_start_hand_during_a_hand.md).
- **A refused out-of-turn action no longer writes to the event log.** When
  a seat acted out of turn, the table returned `TableActionOutOfOrder` but
  first logged `InvalidPlayerAction`, so the refusal changed the table. Now
  it changes nothing, like every other refusal. The error carries the same
  value as before. `SimTable`'s stall check reads a longer log as progress,
  so this also stops a refusal from looking like progress. See
  [DEFECT_053](docs/defects/DEFECT_053_refused_action_writes_the_log.md).

### Changed

- **The ontology now writes down each transition's preconditions**
  (EPIC-124, 3a). `pkcore.ontology.toml` states the rule behind each kernel
  error a transition can return: 26 rules on 7 transitions, over 13
  `PKError` cases. Examples: "seat is the seat that owes the action"
  (`TableActionOutOfOrder`) and "a Bet or Raise is no more than the seat's
  stack" (`InsufficientChips`). The rules are commented out for now.
  `PKError` has no `domain error` role until it is split, and the checker
  refuses a `fails-with` without one. Each transition also lists the errors
  that are not caller rules, and says why. Two old comments named errors that
  are never returned (`AlreadyDealt`, `InvalidBetSize`); they now name the
  real ones (`NoBlankSlots`, `InsufficientIncrement`). See
  [EPIC-124](docs/epics/EPIC-124_Kernel_Ontology.md).
- **Each kernel step now says in its docs how its inputs enter the kernel**
  (EPIC-124, 4c). The 20 `PokerSession` and `Table` methods the ontology
  names as transitions or reads have a `# Domain` section with a role
  (`creator`, `decider`, `specification` or `read model`) and an `Inputs`
  list: for example, `apply_action` takes `seat` as a fact and `action` as a
  player's judgment. The list matches `pkcore.ontology.toml`, which now also
  lists `self: state` for every method that takes `self`.
- **The ontology declares the deck audit's failure events** (EPIC-124a,
  0c). `end_hand` and `abort_hand` reset the table, and the reset logs
  `NotEnoughCards` or `TooManyCards` when the deck is the wrong size, then
  carries on. Both are now in those transitions' `emits`, beside
  `DeckPassesAudit`. `make ontology-report` drops from 24 to 22 HARD.
  EPIC-124a also records the decided fate of every other unemitted event
  case: delete the dead ones in one breaking release, and have the kernel
  emit `AllFoldedTo`, `NewHand`, `ShuffleDeck` and `MoveButton`. See
  [EPIC-124a](docs/epics/EPIC-124a_TableAction_Event_Log.md).
- **`PokerSession` now logs the start of each hand** (EPIC-124a, 1b).
  `start_hand` and `start_hand_with` add `ShuffleDeck` and then `NewHand` to
  the event log, the same two entries, in the same order, as
  `Dealer::start_hand`. `start_hand_with_deck` does not shuffle, so it adds
  `NewHand` only. The shuffle is unchanged, so a seed still deals the same
  cards. A consumer that counts or prints a session's log sees the new
  entries; `pkdealer`'s `GetEventLog` text gains two lines per hand.
- **A fold-win is now in the event log** (EPIC-124a, 1d). When everyone
  folds to one player, `end_hand` pays that player and logs
  `AllFoldedTo(seat)`. Before, a showdown logged its winners but a fold-win
  logged no result at all. The entry carries the seat, not the chips; the
  chips are in the `Winnings` that `end_hand` returns.
- **The kernel ontology check is green and gates `make ayce`** (EPIC-124,
  EPIC-124a Phase 5). `make ontology` exits 0 with no finding. A
  `compile_fail` doc example on `Deck` pins INV-49 ("the only deck is
  `POKER_DECK`"), which only the compiler can hold. `make doctor` now needs
  python3 and a dkskills checkout for `ayce`. The integrator ledger,
  [`docs/PKCORE_LEDGER.md`](docs/PKCORE_LEDGER.md), is generated by
  `make ontology-ledger`: regenerate it, never edit it.
- The test setup helpers in `casino::session`, `casino::table::transition`
  and `bot::sim` are now associated functions of a `Fixture` unit struct,
  not free functions, to match the house rule. Tests only; no behaviour
  change.

## [0.24.4] - 2026-12-19

### Security

- The standalone `perf/` crate now locks `serde_json` 1.0.157. It was on
  1.0.156, which has RUSTSEC-2026-0649 (a `RawValue` from a map skips JSON
  checks) and RUSTSEC-2026-0650 (deep JSON can overflow the stack). The main
  crate already used 1.0.157. This clears the OpenSSF Scorecard
  "Vulnerabilities" alert.

## [0.24.3] - 2026-12-19

### Changed

- A version tag now publishes the crate to crates.io from CI. The new
  `crates-io` job in `.github/workflows/release.yml` runs after the GitHub
  Release is created. It uses crates.io Trusted Publishing, so no API token
  is stored. It refuses to publish if the tag and the `Cargo.toml` version
  differ. Do not run `cargo publish` by hand any more. This also lets the
  OpenSSF Scorecard "Packaging" check find a publishing workflow.

## [0.24.2] - 2026-12-19

### Changed

- The bot marathon test now reads its hand count from `MARATHON_HANDS`
  (default 1000), so long stress runs need no code edit. Run
  `make marathon 10000` or `make marathon MARATHON_HANDS=10000`. The test is
  renamed `bot_marathon__hands_without_error`. CI still runs 1000 hands.

## [0.24.1] - 2026-12-19

### Changed

- Renamed the `cck` example to `ckc`, to match the Cactus Kev's card name used
  elsewhere in the crate. Run it with `cargo run --example ckc`. The README
  now uses the new name.

## [0.24.0] - 2026-12-18

### Changed

- **Breaking (`store` feature): `rusqlite` 0.43 → 0.44 (`libsqlite3-sys`
  0.40 → 0.41), from Dependabot PR #181.** `HUPResult::open_connection`,
  `HUPResult::read_db`, `Connect::in_memory_connection` and the `Sqlable`
  methods now return `rusqlite` 0.44 types. Callers that name them must move
  to 0.44 as well. A crate that also depends on its own `rusqlite` must use
  0.44, because only one `libsqlite3-sys` can link into a build. No known
  consumer is affected: `pkcore.py` and `pkcore.js` turn on `store` but name
  no `rusqlite` type
  ([`RELEASE_AUDIT_0.23.1`](docs/releases/RELEASE_AUDIT_0.23.1.md)). The PR
  merged without a version bump or CHANGELOG line; this entry logs it.

### Fixed

- **`bin/secrets-scan` works with betterleaks 2.x.** CI installs the newest
  betterleaks release, and 2.0 removed `--report-format` / `--report-path`
  and renamed the `dir` command to `filesystem`, so the `Security` workflow
  failed on a usage error. The script now passes `--output <file>.json`
  and uses `filesystem` outside a git work tree. It also stops saying "report
  written" when betterleaks wrote no report.

## [0.23.1] - 2026-12-06

### Changed

- **Dependency bumps from Dependabot (PRs #176–#179).** `zstd` 0.13 → 0.14
  (optional, `store` feature), `itertools` 0.14 → 0.15, and the
  dev-dependencies `rstest` 0.26 → 0.29 and `criterion` 0.5 → 0.8. No public
  API names these crates' types, so callers see no change. The PRs merged
  without a CHANGELOG line; this entry logs them.

## [0.23.0] - 2026-11-28

### Security

- **`rusqlite` 0.34 → 0.43 (`libsqlite3-sys` 0.32 → 0.40).** `cargo audit`
  flags `libsqlite3-sys` 0.32 as RUSTSEC-2026-0459 (CVE-2026-119375 in the
  bundled C SQLite), patched in 0.39. `cargo deny` did not flag it, so only
  the new `security.yaml` caught it. The `fallible_uint` feature is on, so
  `u64` columns read and write as before (an error above `i64::MAX`).

### Changed

- **Breaking (`store` feature): `rusqlite` types in the public API are now
  0.43.** `HUPResult::open_connection`, `HUPResult::read_db`,
  `Connect::in_memory_connection`, and the `Sqlable` methods return
  `rusqlite` 0.43 types. Callers that name them must move to 0.43 as well.
- **`HUPResult::create_table` uses `execute_batch`.** Its SQL holds three
  statements (the table and two indexes), which `rusqlite` 0.35+ rejects in
  `execute`. It still returns `Ok(0)`.

- **MSRV raised from 1.99.0 to 1.100.1.** `rust-version` in `Cargo.toml` and
  `perf/Cargo.toml`, the `rust-toolchain.toml` pin, and the `make doctor`
  check move together. Crates on an older compiler must stay on 0.22.x.
- **GitHub Actions bumped** (still SHA-pinned): `setup-uv` v10.4.0,
  `scorecard-action` v2.6.0, `install-action` v2.90.11, `codeql-action`
  v4.39.5.

### Added

- **Secrets scan.** `bin/secrets-scan` runs betterleaks over the git history
  and writes a dated, redacted report to `docs/betterleaks/`. `make betterleaks`
  runs it alone.
- **`make security-scan`** runs `bin/security-scan`: the secrets scan, then
  `cargo audit` and `cargo deny check advisories`. The new
  `.github/workflows/security.yaml` runs the same script on push and daily.
  `make ayce` is unchanged and does not run it.
- **`make open`** opens the repo's GitHub page in the browser.
- **Weekly Dependabot cargo PRs**, with minor and patch bumps grouped.
- `.editorconfig`, and a CLAUDE.md rule that lists the Rust pins that must
  agree.

## [0.22.0] - 2026-11-22

### Security

- **`rand` 0.9.5 → 0.10.2.** Aikido flags `rand` 0.9.5 as
  `AIKIDO-2026-875754`, patched in 0.10.2. Phase 6 of
  [`DEFECT_051`](docs/defects/DEFECT_051_aikido_pentest_table_guards.md).
  `perf/Cargo.lock` now pins 0.10.2 too.

### Changed

- **Breaking: `rand` types in the public API are now `rand` 0.10.** Every
  `R: rand::Rng` bound (`Cards::shuffle_in_place_with`,
  `PokerSession::start_hand_with`, `Table::act_shuffle_deck_with`,
  `BotProfile::decide`, `preflop_equity`, ...) and `SimTable::with_rng(SmallRng)`
  now take `rand` 0.10 types. Callers must move to `rand` 0.10 as well.
- **Breaking: `BotDecider::decide_seeded` and `on_new_hand_with_rng` take
  `&mut dyn rand::Rng`, not `&mut dyn rand::RngCore`.** `rand` 0.10 renamed
  `RngCore` to `Rng`. To call `random`, `random_range` and the like, import
  `rand::RngExt`, the new name of the old `Rng` extension trait.
- The `entropy` feature enables `rand/sys_rng` (was `rand/os_rng`) and a
  `getrandom` 0.4 WASM switch next to the 0.3 one that `cardpack` still needs.
  Seeded results are unchanged: every seeded test passes as before.

## [0.21.0] - 2026-11-22

The table now refuses moves its rules forbid. An Aikido pentest found six ways
to get an illegal move past `Table`; all six are fixed here. See
[`DEFECT_051`](docs/defects/DEFECT_051_aikido_pentest_table_guards.md).

### Added

- `Table::try_next_to_act` returns `None` when no seat owes an action. The old
  `next_to_act` always names a seat, even after the street is over, and is
  unchanged.
- `GamePhase::is_betting`: the forced bets are posted, so a hand is running.
- `PKError::NoActionPending` and `PKError::BettingNotReopened`.
- Invariants `INV-50`–`INV-52` in `pkcore.ontology.toml`.

### Fixed

- **No action is accepted when nobody owes one.** Every `act_*` method, and so
  `apply_action`, `PokerSession` and `Dealer`, first checks that the forced
  bets are posted, the street is still open, and it is this seat's turn. Before,
  a seat could act before the blinds, raise after the street closed, or bet
  when it was the last player left. These now return `NoActionPending`.
- **A seat gated by TDA 47-A can no longer raise.** The gate was only in
  `raise_bounds`, so `act_raise` and `act_bet` let a gated seat raise. They now
  return `BettingNotReopened`. `AllIn` still becomes a call, as in `0.16.0`.
- **A full-stack `Bet` or `Raise` obeys Pot-Limit and Fixed-Limit.** Any amount
  at or above the stack skipped every check, so a deep stack could shove far
  over the ceiling or past the raise cap. Only a stack under the ceiling now
  skips them; the rest get `ExceedsBettingCap` or `RaiseCapReached`. No-Limit
  is unchanged.
- **Equal blinds: UTG acts first.** With `small_blind == big_blind` the big
  blind was handed the first preflop action. A posted blind no longer counts
  as the last aggressor.
- **A hand history with a `NaN` or infinite `net` or `pot_won` is a Money
  finding**, and `replay` no longer reports it consistent. `NaN` failed every
  comparison, so it passed every check.

### Changed

- Calls that used to succeed now fail: acting before the forced bets, after
  the street is complete, a gated raise, and an over-ceiling full-stack wager.
  Each was a bug, but a caller that relied on one will see an error.

## [0.20.14] - 2026-11-22

### Security

- **No workflow leaves the GitHub token in `.git/config` any more.** Every
  `actions/checkout` step in `audit.yml`, `basic.yaml`, `ci.yml` and
  `codeql.yml` now sets `persist-credentials: false`. No job pushes back to
  the repository, so no job needs the token after checkout, and build
  scripts or tests can no longer read it. Flagged by an Aikido scan.
- **The `table0` example no longer prints the credentials it reads.** The
  `login` command echoed the username and password to stdout, which Aikido
  and CodeQL (`rust/cleartext-logging`) flag. It now prints only the mode.

## [0.20.13] - 2026-11-21

### Security

- **The release workflow no longer runs tagged code with release
  privileges.** `release.yml` was one job that both ran the tag's code (build
  scripts, proc macros, the test suite under `cargo llvm-cov`, and
  `scripts/release_notes.sh`) and held `contents: write` plus `id-token:
  write`. The checkout also left the write token in `.git/config`, so code in
  a pushed tag could read it, or get an OIDC token and sign arbitrary files as
  this workflow. The workflow is now split in two. A read-only `build` job
  checks out with `persist-credentials: false` and uploads the coverage files
  and release notes as an artifact. A `publish` job holds the write and
  signing permissions, never checks out or runs repository code, and only
  signs and uploads those files. Flagged by an Aikido scan ("untrusted
  release-tag contents execute in the privileged publication job"). CI only:
  no API change.

## [0.20.12] - 2026-11-21

### Security

- **`zerocopy` and `zerocopy-derive` move from 0.8.50 to 0.8.58** in
  `Cargo.lock` (and from 0.8.55 in `perf/Cargo.lock`). Older
  `zerocopy-derive` misread a raw-identifier `#[r#repr(...)]` attribute and
  could emit an unsound `FromBytes`/`FromZeros` impl. pkcore never writes
  such an attribute; `zerocopy` comes in only through `rand` (via
  `ppv-lite86`) and the `criterion` dev-dependency. Lockfile-only: no API
  change.
- **`rand` minimum raised from 0.9 to 0.9.5.** Older `rand` let a
  deserialized `UniformChar` carry an out-of-range sampler and build an
  invalid `char`. 0.9.5 validates the range on deserialize (the same fix as
  0.10.2). pkcore does not turn on `rand`'s `serde` feature, so it was never
  reachable here; the floor keeps downstream lockfiles off the bad versions.

## [0.20.11] - 2026-11-17

### Removed

- **The `clap-repl` dev-dependency.** It pinned `reedline 0.38`, which pulls
  in the unmaintained `chrono` (`RUSTSEC-2026-0543`). The `kuhn_repl`,
  `dealer_repl` and `table0` examples now share a small `reedline` loop in
  `examples/common/clap_reedline.rs` that parses each line with clap. Tab
  still completes command names. The `RUSTSEC-2026-0543` ignore is gone from
  `deny.toml`. Dev-only: the published crate never depended on either.

### Changed

- **The REPL examples use `reedline 0.53`** (was `0.38`). `interactive_play`
  matches the new `Signal::CtrlC(_)` shape. The `table0` history file is now
  `generated/table0-repl-history`.

## [0.20.10] - 2026-11-17

### Fixed

- **`SolverCache` no longer serves one bet-size order for another.** The
  cache key sorted each street's bet sizes, but the game tree builds its bet
  actions in the order given. A result solved for `[pot, half]` was served
  for `[half, pot]`, with every bet frequency under the other size's label.
  Sizes are now keyed in input order. The format version goes to `2`, so
  every older entry is a miss once and is solved again.
- **`SolverCache::put` no longer leaves half an entry on disk.** It wrote the
  entry file in place, so a crash or a concurrent `get` could see a partial
  file. It now writes a `.tmp` file and renames it over the entry. `len` and
  `clear` ignore `.tmp` files.
- A new test pins that a turn spot and a river spot get different keys (the
  blank river card already keeps them apart).

### Changed

- **`make lint` passes again on Rust 1.100.** Its clippy flags
  `map(..).unwrap_or_default()` (`map_unwrap_or`). Four call sites now use
  `map_or_default`: `Pluribus::read_in_log`, `TableSnapshot::from_table`,
  `Table::get_seat_handle` and `Table::commentary_last`. Same behaviour.
- **The `SolverCache` tests follow the house test rules.** The module is
  `analysis__gto__solver_cache_tests`, no test name starts with `test_`, and
  the two fixture helpers are associated fns on a `Fixture` struct.
- **`cargo deny` ignores `RUSTSEC-2026-0543` (chrono unmaintained).** No
  fixed version exists. `chrono` reaches pkcore only through the
  dev-dependency `clap-repl 0.3.2` → `reedline 0.38`, used by the REPL
  examples; the published crate does not depend on it. The ignore goes when
  `clap-repl` is replaced.

## [0.20.9] - 2026-11-15

### Fixed

- **`Solver::solve` now gives the same result every run.** Ranges are hash
  sets, so the order of hand pairs changed between runs and between two
  separately parsed copies of the same range. CFR updates regrets pair by
  pair, so the order changed the equilibrium and the exploitability. The
  solver now sorts each side's hands (and drops duplicates) before it pairs
  them, and sums the best response in a fixed order. EPIC-130 needs this to
  record fixtures.
- **`SolverCache` no longer serves results from older solver code.** Entry
  files now start with a `PKSC` header and a format version. An entry with
  no header or another version is a miss, so results cached before the
  `0.20.7` effective-stack fix are solved again. Existing cache files all
  become misses once. `contains` now agrees with `get`: it is `true` only
  for an entry that `get` can read.
- **`EquityEngine::compute` no longer panics when dead cards use up the
  deck.** If the dead cards, the board and the exact hands left no cards and
  a random seat still needed two, the Monte Carlo draw picked from an empty
  range and `rand` panicked. `compute` now counts the cards that random and
  range seats and the rest of the board need, and returns
  `PKError::NotEnoughCards` when too few are left. An exact spot with too
  few runout cards used to return `InvalidHand`; it now returns
  `NotEnoughCards` too.

## [0.20.8] - 2026-11-15

### Changed

- **CI actions are bumped to their newest pinned releases.** This folds the
  Dependabot PRs #160–#164 into one change. `astral-sh/setup-uv` goes from
  v7.6.0 to v10.3.3, `dtolnay/rust-toolchain` moves to a newer `v1` commit,
  `taiki-e/install-action` goes from v2.87.28 to v2.88.0, `Swatinem/rust-cache`
  goes from v2.9.2 to v2.9.3, and `github/codeql-action` goes from v4.38.3 to
  v4.39.1. Every action stays pinned to a full commit SHA. Dependabot missed
  three uses of the same pins, so this change also updates them: the
  `dtolnay/rust-toolchain` step in `.github/actions/rust-toolchain/action.yml`
  and the CodeQL `init` and `analyze` steps in `.github/workflows/codeql.yml`.
  No library code or public API changed.

## [0.20.7] - 2026-11-14

### Fixed

- **The GTO game tree is now capped by the effective stack**
  ([`DEFECT_045`](docs/defects/DEFECT_045_game_tree_ignores_the_effective_stack.md)).
  `GameTree::build_river` and `GameTree::build_turn` never read
  `SolverConfig::effective_stack`, so a bet could be bigger than the stack
  and the solver paid out pots no player could build. With pot 500 and stack
  100, a 2x-pot bet made a 2,500 pot; it is now an all-in of 100 and a 700
  pot. Each bet is capped at what the players have left, and money called
  on the turn comes off the river stack. A bet that comes to zero chips is
  dropped. Sizes that cap to the same all-in keep one `Bet` action, labelled
  with the smallest size. A stack of `0` means check down. Trees with deep
  stacks do not change. There is no change to the public API.

## [0.20.6] - 2026-10-28

### Changed

- **The `docs/` folder is sorted into subfolders.** Analyses and reports are
  in `docs/analysis/`, audits in `docs/audits/`, root-cause notes and reviews
  in `docs/defects/`, feature notes and the gRPC guides in `docs/features/`,
  and the 0.2.0 migration guide in `docs/releases/`. All Markdown links, the
  `.okf` bundle's GitHub links, and the code comments that cite
  `docs/audits/KERNEL_PURITY_AUDIT.md` now use the new paths. This also fixes
  four links in `AI-BOM.md` and `ROADMAP.md` that an earlier search-and-replace
  had broken.

## [0.20.5] - 2026-10-28

### Added

- **Fuzz targets for the string parsers** (`fuzz/`, OpenSSF Scorecard
  "Fuzzing"). Two `cargo-fuzz` targets feed random text to the card parsers
  (`Cards`, `Board`, `HoleCards`, `Five`, `Seven`, then rank the hand) and the
  range parsers (`Combos`, `WeightedCombos`, then expand to `Twos`). A first
  60-second run of each found no panic. `fuzz/` is its own workspace, like
  `perf/`, and is not in the published crate. Run it with `make fuzz`
  (nightly and `cargo install cargo-fuzz`); lint it with `make fuzz-check`.
- **Signed release assets** (Scorecard "Signed-Releases"). `release.yml` now
  makes a keyless Sigstore signature with SLSA build provenance over
  `coverage-html.tar.gz` and `lcov.info`, and attaches the bundle as
  `pkcore-vX.Y.Z.sigstore.json`. Check an asset with
  `gh attestation verify lcov.info -R ImperialBower/pkcore`. Releases before
  0.20.5 stay unsigned.
- **`.github/CODEOWNERS`**, so the "Require review from Code Owners" branch
  rule has an owner to ask.

### Fixed

- **`Combo::from_str` no longer prints to stdout.** An unknown range token
  printed `Unable to process …` before it returned
  `Err(PKError::InvalidComboIndex)`, so every caller of `Combo`, `Combos` and
  `WeightedCombos` parsing got output it did not ask for. The fuzz run found
  it: 1.9 million lines in 60 seconds. The error is unchanged.

## [0.20.4] - 2026-10-28

### Added

- **`pkcore.ontology.toml`, the kernel's written contract** (EPIC-124, Phases
  0–4 and 7). One file at the crate root says what the Rust signatures cannot:
  which modules are not the kernel, what each kernel type means, 49
  invariants, the 13 `PokerSession` steps that change a table and the 7 that
  only ask, the class of each argument (a player's `action` is a judgment, a
  shuffled deck is entropy), and 6 obligations the shell carries. Integrators
  (`pkdealer`, `pkcore.js`, `pkwasm`) can now read the rules instead of
  guessing and re-checking them. The kernel is the default feature set; the
  bots, hand histories, Kuhn, the GTO solver, storage and `Dealer` are listed
  as not the kernel. The dkskills checker does not pass yet: 25 `TableAction`
  cases are emitted by no `PokerSession` step.
  See [EPIC-124](docs/epics/EPIC-124_Kernel_Ontology.md).
- **Each invariant now names its ID and its tests** (EPIC-124, Phases 5–6).
  The 49 `# Domain` invariant bullets start with `INV-n:`, and 48 are pinned
  by a `// pins: INV-n` marker in a test. 15 new tests fill the gaps: the
  fixed-limit raise cap refuses a third raise and changes nothing, the
  street counters reset when the bets are swept, a blank card is `0`, an
  invalid number is a blank, each card is one `Bard` bit, the deck is in
  card-number order, and more. One invariant stays unpinned and says why:
  `Deck` having one value is held by the compiler, not a test.
- **`make ontology`, `make ontology-report` and `make ontology-ledger`**
  (EPIC-124, Phase 8). They run the dkskills checker on the ontology; set
  `DKSKILLS` to a dkskills checkout (`make doctor` says whether one is
  found). The ledger target writes `docs/PKCORE_LEDGER.md` only when the
  check passes. None is in `make ayce` or CI yet, because the check is
  still red.
- **The ontology now says a failed chip audit is logged.** `end_hand` and
  `abort_hand` declare `ChipAuditFailed` under `emits-on-error`: when the
  audit fails they return `Err` *and* leave the entry in the event log,
  beside the hand it broke. Needs the dkskills checker with
  `emits-on-error`. The other 24 event cases are planned in
  [EPIC-124a](docs/epics/EPIC-124a_TableAction_Event_Log.md).

### Fixed

- **`Six` and `Seven` no longer rank a hand with a blank slot.** A royal
  flush plus one blank ranked as a royal flush; it now gets no rank (`0`),
  the same as `Five`. Code that ranks a hand before every card is out no
  longer reads a hand that does not exist.
  [`DEFECT_048`](docs/defects/DEFECT_048_six_and_seven_rank_a_hand_with_a_blank.md).
- **`SevenEval` now sorts by hand rank, the same way it compares equal.** It
  compared equal by rank but sorted by its cards, so two equal hands could
  sort as different and a worse hand could sort above a better one.
  [`DEFECT_049`](docs/defects/DEFECT_049_seven_eval_ord_disagrees_with_eq.md).
- **`StartingHands` no longer panics on more than nine hands.** Parsing or
  converting 20 or more cards now returns `PKError::TooManyCards`;
  `StartingHands::from(Vec<Two>)` keeps the first nine hands.
  [`DEFECT_050`](docs/defects/DEFECT_050_starting_hands_panics_past_nine_hands.md).
- `HupCache::lookup_odds` now names its domain role (`read model`). Its
  `# Domain` block had none, which stopped every `/dddocs` and ontology check.

## [0.20.3] - 2026-10-28

### Changed

- **Source comments now point to other ways of doing the same work.** Two
  open-source projects do some of pkcore's jobs differently. HenryRLee's
  [PokerHandEvaluator](https://github.com/HenryRLee/PokerHandEvaluator)
  (Apache-2.0) is referenced in `lookups`, `Five::find_in_products`,
  `Six`/`Seven::hand_rank_value` and `OmahaHigh::eval`. It ranks hands by
  perfect hash and needs no best-5-of-N loop.

### Fixed

- **`make lint` and `cargo doc` pass again.** The new `Seven::hand_rank_value`
  comment had a bare type name and a bare URL. Clippy (`doc_markdown`) and
  rustdoc (`bare_urls`) both reject those under `-D warnings`. The name is
  now in backticks and the URL is in `<` `>`. There is no change in
  behaviour.

## [0.20.2] - 2026-10-26

### Fixed

- **The big blind now moves one player per hand when chairs are empty.**
  Blinds are placed by position (TDA 2024 Rule 32, dead button), but the
  button did not move by that rule. `Table::button_up` moved it one chair,
  so with players on seats 0, 1 and 5 of six chairs, seat 5 posted the big
  blind four hands in a row; heads-up with empty chairs, one player posted
  it five times in a row. `Dealer::start_hand` moved it to the next
  occupied seat, so in the same three-handed game seat 0 never posted the
  big blind. `button_up` now moves the button until the big blind reaches
  the next player after the last big blind posted. The button and small
  blind can land on an empty chair; when the last big blind left, the small
  blind is dead. Heads-up, the button stays on the small blind's chair
  (Rule 34). `Dealer::start_hand` and `SimTable` both use it. With every
  chair taken, nothing changes. See
  [DEFECT_044](docs/defects/DEFECT_044_big_blind_skips_players_past_empty_chairs.md).

## [0.20.1] - 2026-10-25

### Added

- **`make doctor`** checks that the tools the Makefile targets use are
  installed. It prints ✓ or ✗ for each tool, and the install command for
  each ✗. There was no single way to see what a new machine was missing.
  It fails only when a tool `make ayce` needs is missing. The other two
  groups are optional targets (nightly, `cargo-deny`, `samply`, …) and
  the WIT and component tools that
  [EPIC-91](docs/epics/EPIC-91_Kernel_on_seL4.md) needs: `wasm-tools`,
  `wit-bindgen` and `wasmtime`.

## [0.20.0] - 2026-10-25

### Added

- **`Game::dead` now reaches every street.** In 0.19.0 only the turn used
  it. Now the preflop and the flop use it too:
  - `Game::street_equities` removes dead cards on the preflop, flop and
    turn. (The river has no cards left to deal.)
  - `FlopEval::with_dead` and `CaseEvals::from_holdem_at_flop_with_dead`
    skip every turn-and-river runout that uses a dead card.
    `FlopEval::try_from(Game)` uses them.
  - `DealEval::with_dead` sends the hands and the dead cards to the equity
    engine. It does not use the heads-up chart, because the chart assumes a
    full deck. An empty `dead` gives the same result as `DealEval::new`.
- **`Game::check_dead`** returns `PKError::DuplicateCard` when a dead card is
  also in a hand or on the board. `street_equities`, `TurnEval::try_from`
  and `FlopEval::try_from` run it first. This is the same rule as
  `EquityRequest::dead`. `with_dead` itself does not check, and it replaces
  any earlier set. It does not add to it.
- `Display` for `Game` adds ` DEAD: …` when `dead` is not empty.

### Changed

- **`Table::build_game` fills `Game::dead` from the table's muck**, which
  holds the burn cards and every folded hand. So `FlopEval`, `TurnEval` and
  `street_equities` on a live table no longer count those cards as live.
  Odds from a table after a fold or a burn will differ from 0.19.0. That is
  the fix: the 0.19.0 numbers counted cards that cannot be dealt. See
  `docs/defects/DEFECT_043_dead_cards_reach_only_the_turn.md`.

### Fixed

- The 0.19.0 entry below named `Game::turn_remaining` as API. It is
  `pub(crate)`, so it was removed from that entry.

## [0.19.0] - 2026-10-25

### Added

- **Dead cards on `play::game::Game`.** `Game` has a new `dead: Cards` field,
  and `Game::with_dead` sets it. This mirrors `EquityRequest::dead`
  (0.18.0) at the matching level: `Game::turn_case_evals` (and everything
  built from it — `TurnEval::case_evals`, `Outs::from`) now removes `dead`
  cards from every river it enumerates. Only the turn used `dead` in this
  release; 0.20.0 extends it to every street.
  Before this, a card already known to be gone — a folded hand, a burn
  card, an exposed card — had nowhere to go on `Game`, so it was still
  enumerated as a live out; callers filtered the result by hand instead.
  An empty `dead` gives the same cases as before. See
  `docs/defects/DEFECT_042_turn_case_evals_has_no_dead_cards.md`.

### Changed

- **Breaking:** `Game { hands, board }` struct literals no longer compile;
  construct with `Game::new(hands, board)` (optionally chained with
  `.with_dead(dead)`) instead.

## [0.18.0] - 2026-10-24

### Added

- **Dead cards on equity requests.** `EquityRequest` has a new `dead: Cards`
  field, and `EquityRequest::with_dead` sets it. Dead cards are cards you know
  are out of play but that no seat holds: a folded hand, a burn card, an
  exposed card. The engine takes them out of the deck before it deals any
  runout, any random seat, or any range holding. Before this, a folded hand's
  cards went back into the deck, so an odds display could count an "out" that
  was face up in the muck. A dead card that repeats a seat's card or a board
  card is `PKError::DuplicateCard`. An empty `dead` gives the same integer
  tallies as before, for exact enumeration and for seeded Monte Carlo. See
  [EPIC-123](docs/epics/EPIC-123_Dead_Cards.md).
- **A perf workload for the reduced deck.** `equity.exact.turn_dead_2` times
  a turn request with two dead cards (42 river cards, not 44).
- **Reading notes for *The Mathematics of Poker*.** Bill Chen and Jerrod
  Ankenman's book is the source
  [EPIC-122](docs/epics/EPIC-122_Exact_Equity.md) cites for equity and card
  removal. [docs/mop/README.md](docs/mop/README.md) indexes all 30 chapters
  by print-edition page. Each note explains a page in our own words and
  links the pkcore code that does the same thing. Chapter 1 is drafted.
- **`tests/mop.rs` reproduces the book's worked numbers with pkcore.** The
  Chapter 1 checks count real cards and ranges: pocket aces 1 in 221, heart
  or ace 4 in 13, a suited hand flopping a flush 33 in 3920, the 34 hands in
  {AA, KK, QQ, AKs, AKo}, and the book's coin and dice bets through `Ev`.
  Every check compares exact ratios, so a disagreement between pkcore and
  the book cannot pass by rounding. All 11 agree.

### Changed

- **Breaking: `EquityRequest` struct literals need the `dead` field.** Code
  that builds `EquityRequest { players, board, opts }` no longer compiles.
  Add `dead: Cards::default()` to the literal, or build the request with
  `EquityRequest::new` and set the board after. `EquityRequest::new` keeps its
  signature. The in-repo callers (the bot deciders, the examples, the perf
  catalog) pass an empty `dead`, so they compute what they did before.
- **The perf equity catalog lives on a type.** The fixtures and `make`
  functions in `perf/src/catalog_equity.rs` are now associated functions of
  a unit struct, `EquityCatalog`, and `equity_workloads()` is
  `EquityCatalog::workloads()`. This follows the project rule that no
  function stands outside an `impl`. The `perf/` crate is internal, so no
  deprecated wrapper is kept. The workloads and their names do not change.

## [0.17.4] - 2026-10-24

### Added

- **A guide to how pkcore reads card and range strings.**
  [docs/ANALYSIS_String_Parsing.md](docs/analysis/ANALYSIS_String_Parsing.md) walks
  both parser families: card strings (`AS KD 9C` → `Card`, `Cards`, `Two`,
  `Board`, `HoleCards`, the Pluribus log form) and range strings
  (`66+, AJo, JJ-99, AA:0.5` → `Combo`, `Combos`, `WeightedCombos`, `Twos`).
  It records the accepted characters, separators and error for each step,
  and lists current behaviour that surprises callers: range tokens split on
  commas only (so `66+ AJo` fails), repeated cards are dropped silently, a
  mismatched span such as `AKs-AJo` returns an empty range with no error,
  and `KQ+` includes AK. No code changed.

### Fixed

- **Two OKF knowledge-bundle concepts described code that does not exist.**
  `.okf/gto-combos.md` and `.okf/cactus-kev-lookup.md` were pasted chat
  output. The first described a regex tokenizer. The second gave the wrong
  `Card` bit layout, skipped the `UNIQUE_5` lookup step, and cited `ckc-rs`,
  which pkcore does not use. Both now match the code. Agents that read the
  bundle were being told the wrong thing.

## [0.17.3] - 2026-10-22

### Fixed

- **A replayed table logs the streets it lays.** `HandHistory::lay_street`
  set a recorded flop, turn or river on the replay's table without the
  `DealtFlop`, `DealtTurn` or `DealtRiver` log entry the engine's `deal_*`
  writes, so `Streets::from_event_log` could not read a replayed table's log
  back as a hand: a hand taken over mid-replay and played on by the engine
  could not be rebuilt. The entries are now logged; replays are otherwise
  unchanged. See [DEFECT_041](docs/defects/DEFECT_041_replay_log_has_no_streets.md).

## [0.17.2] - 2026-10-21

### Removed

- **`scripts/setup_python_grpc.sh`.** It was the one unpinned dependency in
  the repo: a bare `pip3 install grpcio grpcio-tools`, which OpenSSF
  Scorecard's Pinned-Dependencies check flagged. pkcore has no gRPC code
  any more (the examples are retired), so the script went instead of being
  hash-pinned. Stub generation stays as the `setup-python` target in
  `proto/Makefile.grpc`; the three gRPC docs now point there. Decision
  recorded in [EPIC-94](docs/epics/EPIC-94_OpenSSF_Scorecard.md), Phase 0b.

## [0.17.1] - 2026-10-21

### Changed

- **GitHub Release pages open with a scannable summary.** The release body
  used to be the CHANGELOG section pasted in whole, so a release like 0.17.0
  read as pages of prose. `scripts/release_notes.sh` now prints each
  `### Added` / `### Changed` / `### Fixed` group as one line per entry,
  holding only the entry's bold lead, and folds the full CHANGELOG text under
  a closed "Full changelog" disclosure beneath it. Coverage and the commit
  list follow as before. The CHANGELOG file itself is unchanged; the summary
  is derived from the bold lead each entry already starts with, and an entry
  without one is summarised by its first line. `make release-notes
  TAG=vX.Y.Z` previews the new shape.

## [0.17.0] - 2026-10-19

### Added

- **`HandHistory::validate`, `Finding` and `Rule`** (`hand-histories`). A hand
  history is a claim; `validate` checks it and returns every disagreement, not
  the first, each a `Finding` naming the YAML path at fault (`board`,
  `players[1].hole_cards`, `streets.preflop.actions[3].seat`) and the `Rule` it
  broke. An empty result means the hand is a complete, legal record that
  replays: `replay()` and `cursor()` succeed on it. Stud, stud hi-lo and razz
  return one `Rule::Unsupported` finding; every other game is checked by these
  rules.
  **Cards**: every card string parses, no card appears twice across the hole
  cards and board, the board is 3 to 5 cards and agrees with the streets.
  **Seats**: seats are unique and inside `table.seats`, the button is inside
  the table, every action is by a listed seat that has not folded, and every
  starting stack is a whole, non-negative number of chips; a gap between
  seats is fine, and so are a dead button (on an empty chair) and a zero
  `post` by an empty chair (the dead small blind). A hand the engine cannot
  set up (a listed player with no chips in a blind) is one finding at
  `players` naming the engine's error.
  **Order**, **Legality** and **Amount** come from a walk of the hand through
  the engine. Each action is by the engine's next seat to act; an action out
  of turn stops the walk. A bet or raise below the minimum and not all in,
  larger than the stack, or made when no raise is open, and a check facing a
  bet, are each repaired (to the minimum, an all-in, a call, or a check) so the
  walk goes on, and the first repair adds "pots, nets and amounts after this
  point are not checked". A recorded amount and every stake are whole numbers
  of chips (NaN, negative and infinite numbers are findings), and an amount is
  the engine's: a `call` records the chips it adds or the caller's street
  total after it (one matching neither is a finding), a `bet`, `raise` or
  `all_in` the seat's street total after it.
  **Pot**: each street's `pot` is the engine's pot after the street's last
  action, antes and blinds included; when everyone else folds, the pot with or
  without the uncalled bet, or the engine's own log's reading, is accepted.
  **Result** (Hold'em, on the record alone): `best_hand` is a best five of the
  seat's hole cards and the board, `hand_rank` is pkcore's, and at showdown the
  best hand is marked `win` (or `tie` when split).
  **Money**: no seat loses more than its starting stack, the nets sum to zero,
  and, when the walk played every action without a repair, each `net` is the
  engine's.
  **Incomplete**: the record runs to the end of the hand. One that stops with
  two or more seats still in (an action or a street missing, no `streets`, or
  a board given only in `board` for a hand that went all in) is a finding at
  the last street's path; partial records are not supported.
  One fault, one finding: an Amount finding suppresses the walked Pot and
  Money findings it would cause. `tests/defects/validate/` holds
  `data/hands/the_hand.yaml` as it stood before DEFECT_040, which reports its
  wrong winner, its rank value outside its class and its loss larger than the
  stack. See [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).
- **`PKError::ReplayAmountMismatch { seat, recorded, engine }`**, the error
  `replay` returns for a recorded amount the engine disagrees with.
- **`HandHistory::cursor`, `Replay` and `ReplayEvent`** (`hand-histories`): a
  hand history replayed one step at a time, for a table control that steps
  through a hand or scrubs back and forth. `cursor()` plays the hand once and
  lists its events: `Forced` (the starting table, forced bets posted), each
  recorded action the engine applies (`Action`, with its street and its index
  in the street's `actions`; recorded posts are part of `Forced`), a `Deal`
  before the flop, turn and river, one `Return` for chips nobody matched (an
  uncalled bet, or the part of an all-in a shorter stack could not call: the
  top contributor's total over the second-largest contribution, which goes
  back to that seat and is not a win), `Showdown` when two or more seats are
  still in after the river, and one `Award` per share of each pot won (a
  split pot gives one per winner, a side pot one per pot and winner, and a
  fold-win its award with no showdown). `ReplayEvent` is `#[non_exhaustive]`.
  The table at each event holds the hand's own remaining deck (Hold'em and
  Omaha), so `Replay::table()` is a takeover point: deal on from it and the
  record's next cards come out. The cursor stands on
  event 0; `step()` applies the next event (`Ok(false)` at the end), `seek(i)`
  rebuilds the table and applies events `0..=i`, so scrubbing back gives the
  same table as walking forward, and `at()` is the index of the last event
  applied. At the end the pot is empty and every stack is the one `replay()`
  reports. `cursor()` returns `Err` exactly when `replay()` does, a mismatched
  amount included, because `replay_with` and the cursor share one walk. See
  [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).
- **`HandHistory::stacked_deck` and `PokerSession::start_hand_with_deck`**
  (`stacked_deck` needs `hand-histories`). A recorded hand's cards are a deal
  from a deck, and `stacked_deck` builds that deck: 52 cards in the order the
  engine draws them (hole cards one a pass from the seat after the button,
  skipping empty chairs, as many passes as the game has hole cards, then a
  burn, the flop, a burn, the turn, a burn, the river), so the engine deals the
  record's hole cards to the record's seats and its board on the streets.
  Whatever the record leaves open (a folded player's cards, the burns, an
  undealt river) comes from the unused cards in deck order. Duplicate recorded
  cards are `DuplicateCard`, a wrong card count `InvalidCardCount`, and any
  game but hold'em and Omaha (stud, razz, Omaha hi-lo, Kuhn, draw)
  `NotImplemented`. `start_hand_with_deck(deck)` is `start_hand_with`
  without the shuffle, so play can carry on from a recorded hand ("take over
  from here"); a deck that is not exactly 52 cards is refused with
  `InvalidCardCount` and the session is left as it was. `start_hand` and
  `start_hand_with` behave as before. To take over part way through a hand,
  use `Replay::table()` at that event. See
  [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).
- **The hand-history corpus test** (`tests/hand_history_corpus.rs`,
  `hand-histories`). Every `*.yaml` under `data/hands/` and `tests/defects/`,
  one hand or a collection, validates clean, and a failure prints one
  `file: finding` line each. `data/hands/legacy/` (recorded under the
  pre-dead-button blind rule) and `tests/defects/validate/` (wrong on purpose)
  are left out. A defect fixture that breaks a rule on purpose is named in an
  allowlist with its reason and must still break it: today only `DEFECT_014`,
  whose legacy `seats` field holds the player count. Every hand that validates
  clean must also build a `cursor()`, and a file that holds no hands fails. See
  [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).

### Changed

- **`replay()` and `replay_with()` reject recorded amounts the engine
  disagrees with.** Before applying a `call`, `bet`, `raise` or `all_in` they
  compare its `amount` with the engine's, using the same comparison as
  `validate`, and return `PKError::ReplayAmountMismatch` on a difference. A
  call may record the chips it adds or the caller's street total; a history
  replay accepted only because the amount was ignored (a call matching neither
  reading, a call larger than the stack, an amount that is not a whole number
  of chips) now fails. Histories
  written by `HandHistory::from_table_state` record amounts the engine's way
  and replay as before. See [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).

- **Replay moved from `bot-profiles` to `hand-histories`.** `HandHistory::replay`,
  `replay_with`, `HandCollection::replay_all` and `ReplayResult` now need only
  `hand-histories`; a build with `bot-profiles` and without `hand-histories` loses
  `replay` (EPIC-93).
- **Hand-history seats are documented as 0-based** (they always were): the
  `seat` and `button` fields on the format types now say so, and `Action::amount`
  states what it records: for `call`, the chips the action adds or the
  caller's street total after it (both are accepted); for `bet`,
  `raise` and `all_in`, the total the player has bet on the street after the
  action. See [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).
- **`examples/yaml_audit.rs` validates.** It reads one hand or a
  `HandCollection` and prints every `validate()` finding as
  `path: message (Rule)`, in place of its own card-string checks; when a hand
  validates clean it still replays it and compares the stacks. A file that
  holds no hands exits 1: nothing checked is not a pass.
  `cargo run --features full --example yaml_audit -- data/hands/the_hand.yaml`
  passes.
- **CI's wasm32 job runs `make check-wasm`**, which checks the library in
  three configurations: the default features, pkarena0-web's set
  (`equity,bot-profiles,hand-histories,player-stats`), and bowery's
  (`equity,hand-histories,bot-profiles`, new). It used to check only the
  default build.

### Fixed

- **Replay now posts the ante in Hold'em and Omaha** (`DEFECT_040`).
  `HandHistory::replay` and `replay_with` built no-limit Hold'em and pot-limit
  Omaha tables with blinds only, so a hand recorded with `stakes.ante`
  replayed 200 chips light per player (a six-handed `400/800/200` hand showed
  a pot of 8,200 where 9,400 was dealt). Stud already posted its ante.
  Fixed-limit Hold'em still takes its blinds from the bet sizes and posts no
  ante. The table construction moved to one crate-internal builder, `replay_table`,
  so later checks and a step-by-step replay start from the same table. See
  [EPIC-93](docs/epics/EPIC-93_Faithful_Replay.md).
- **`data/hands/the_hand.yaml` is recorded from the engine, not typed**
  ([DEFECT_040](docs/defects/DEFECT_040_the_hand_yaml.md)). The file had the
  wrong season, stakes and table, swapped the hole cards, crowned the full
  house over the quads, and bet amounts no stack could pay. It is now the
  output of `cargo run --features full --example record_the_hand` (new,
  `hand-histories`): High Stakes Poker Season 2, Episode 11, $300/$600 with a
  $100 ante, all eight players, the button on Brunson, Hansen's 287,100 all in
  on the river, a 575,700 pot, and Hansen's quad fives (124) over Negreanu's
  sixes full (271). It passes `HandHistory::validate` clean. Negreanu's
  387,100 and the six folders' 100,000 are estimates and the file's header
  says so. New fixtures: `TestData::the_hand_broadcast_table` and
  `TestData::the_hand_line` (the 19 actions); `examples/the_hand.rs` plays
  them too, at the broadcast's stakes instead of 50/100.
- **The Hand's fixtures deal the broadcast's cards** (DEFECT_040 items 8 and
  9). `TestData::the_hand_seats` gave Eli Elezra the river card `8♠`; he held
  `8♣ 3♥`. `TestData::the_hand_cards_dealable` had Amnon Filippi's second card
  missing and one burn card where the plain `Table` burns three, so
  `TestData::the_hand_table` dealt `6♦ 5♥ 5♠ A♠ J♠`; it now deals
  `9♣ 6♦ 5♥ 5♠ 8♠`. The burns are the ones `HandHistory::stacked_deck` picks,
  so the recorded hand rebuilds the fixture's deck card for card. "Antonio
  Esfandari" is spelled Esfandiari. `TestData::the_hand_cards` listed `9♣`
  twice and left out Filippi's `2♣`; it is now the hand's 21 cards once each.
- **`HandHistory::from_table_state` writes the flop in the order it was
  dealt** (DEFECT_040). The event log carries the flop as a set, so the flop
  came out in deck order (`5♥ 6♦ 9♣`) beside a board in dealt order
  (`9♣ 6♦ 5♥`), and `validate` reported a recorded hand's own cards. When the
  board's first three cards are the logged flop, the flop now takes the
  board's order.

## [0.16.0] - 2026-10-17

### Added

- **`HandHistory::replay_with`** replays a hand like `replay` and calls a
  closure after each recorded action with a `ReplayStep` (street, position in
  that street's `actions` list, the action) and the `Table` as it stands. It
  lets a caller check table state in the middle of a hand, which the final
  `ReplayResult` cannot show. `replay` now calls it, so there is one replay
  engine. New public types: `ReplayStep` and `ReplayStreet`.
- **Defect hands.** `tests/defect_hands.rs` replays every
  `tests/defects/DEFECT_*.yaml` file. Each file is a normal hand history, named
  after the defect it reproduces, plus an `expect:` block (table state after a
  given action) and a `final:` block (consistency and final stacks) that only
  the runner reads. There are 19 files for 16 defects. The folder is read on
  every run, so a new file needs no rebuild. `tests/defects/README.md` lists
  which defects have a file, which do not and why, and which files were shown
  to fail when their bug was put back.
- **`RegretAccumulator::with_floor`, `floors` and `scale_signed`.** The CFR+
  floor is now a switch, on by default. `scale_signed` multiplies positive and
  negative regret by different factors, as DCFR needs.

### Changed

- **`full` now includes `pokerbench`.** The module was in no umbrella
  feature, so `make lint`, `make ayce`, the docs build and the pedantic clippy
  job never compiled it. It needs only `csv` and `json`, which `full` already
  has.
- **`full` now includes `bot-training`.** It was in no umbrella feature
  either, so `make lint` and the clippy CI job never compiled `bot::training`,
  and 16 pedantic clippy warnings built up there. They are fixed: the casts of
  small counts are marked as exact, and two small cleanups. It needs no new
  dependency, since `full` already has everything it turns on. Its one visible
  effect in `full`: `ExploitConfig` now derives `Serialize` and `Deserialize`.
  The extra CI run for it is removed, since the main jobs now cover it.
- **`full` now includes `store`.** The SQLite HUP store and the zstd Binary
  Card Map were in no umbrella feature either, so `make lint`, the pedantic
  clippy job and the main test job never compiled them. Only the coverage job
  and the docs.rs build did, through `--all-features`. It adds `rusqlite` and
  `zstd` to a `full` build. The lean builds do not change, and
  `make check-purity` still keeps both out of them. The `store` code needs no
  data files to test: without `generated/bcm.zst` it returns
  `Err(BcmUnavailable)`.
- **The PokerBench parsing helpers live on `PokerBenchParser`.** The 18
  crate-private functions in `pokerbench::parse` are now associated functions
  of a crate-private unit struct, per the house rule of no free functions. No
  public API changed.
- **The `RuleBasedDecider` helpers live on `RuleBasedDecider`.** The 13
  private free functions in `bot::decider` (equity, outs, bet sizing) only
  served that decider, so they moved into an `impl RuleBasedDecider` block. No
  public API changed.
- **The `hand_history` helpers live on the types they serve.** The 8 private
  free functions moved into `impl` blocks: the serde defaults and the replay
  helpers onto `HandHistory`, `hand_has_position` onto `HandCollection`, and
  `table_action_to_hand_action` onto `Streets`. The serde `default` paths now
  read `"HandHistory::default_format_version"`. No public API changed.
- **The preflop equity functions live on `PreflopEquity`.** A new unit
  struct in `bot::preflop_equity` holds them, per the house rule of no free
  functions. `hup_equity_vs_range` is now `PreflopEquity::hup_vs_range`, and
  `preflop_equity` is now `PreflopEquity::compute`. The old names still work
  for this release; see Deprecated.
- **The exploit helpers live on the types they serve.** `adjust_profile` is
  now `ExploitConfig::adjust_profile`, `scale_percentage` is now
  `Percentage::scaled`, and `largest_active_opponent` is now
  `TableSnapshot::largest_active_opponent`. The five private rule helpers are
  private methods of `ExploitConfig`. The old names still work for this
  release; see Deprecated.
- **The draw equity functions live on `DrawEquity`.** A new unit struct in
  `bot::draw_equity` holds `outs_against`, `outs_equity` and the five private
  helpers. The function names did not change. The old free functions still
  work for this release; see Deprecated.
- **The range model functions live on `RangeModel`.** A new unit struct in
  `bot::range_model` holds `villain_range`, `villain_specs`,
  `villain_range_specs` and the private `widen_by_reads`; the names did not
  change. `combos_from_weighted` is now `WeightedRange::to_combos`, since it
  reads only the range. `MIN_HANDS_FOR_READ` stays at its old path. The old
  free functions still work for this release; see Deprecated.
- **The hand order functions live on `HandOrder`.** A new unit struct in
  `bot::hand_order` holds them, with shorter names: `hand_ordering` is now
  `HandOrder::ordering`, `range_of_width` is now `HandOrder::range_of_width`,
  and `derive_hand_ordering` is now `HandOrder::derive`. The old names still
  work for this release; see Deprecated.
- **The training evaluator functions live on `Evaluator`.** A new unit
  struct in `bot::training::evaluator` holds `default_field`, `evaluate` and
  the three private session helpers; the names did not change. The old free
  functions still work for this release; see Deprecated.
- **The parameter encoding functions live on `Encoding`.** A new unit struct
  in `bot::training::encoding` holds `encode`, `decode` and `ranges`; the
  names did not change. `DIM`, `LO` and `HI` stay at their old paths. The old
  free functions still work for this release; see Deprecated.
- **The Binary Card Map loaders live on `SevenFiveBCM`.** That type already
  writes the BCM file (`generate_bin`) and names its path (`get_filepath`), so
  reading it back belongs there too. `load_bc_rank_map` is now
  `SevenFiveBCM::load_rank_map`, and `bc_rank_hashmap` is now
  `SevenFiveBCM::rank_map`. The `BC_RANK_HASHMAP` static stays where it is.
  The old names still work for this release; see Deprecated.
- **`cache_key` lives on `SolverCache`.** The key names the file the cache
  reads and writes, so `analysis::gto::solver_cache::cache_key` is now
  `SolverCache::cache_key`. The key value did not change, so cached solves
  still hit. The old name still works for this release; see Deprecated.
- **The distinct-matchups CSV reader lives on `Masked`.**
  `util::csv::distinct_shus_from_csv_as_masked_vec` is now
  `Masked::distinct_from_csv`, next to `Masked::distinct`. It still needs the
  `csv` feature. Its docs no longer claim it panics: it never did, it logs and
  returns an empty `Vec`. `DISTINCT_SHUS_CSV_PATH` stays in `util::csv`. The
  old name still works for this release; see Deprecated.
- **`score_action` lives on `ActionScore`.** It builds an `ActionScore`, so
  `pokerbench::score_action` is now `ActionScore::score`. The scoring is
  unchanged. The old name, and its `pokerbench::score_action` re-export, still
  work for this release; see Deprecated.
- **The embedded HUP chart lookup lives on `HupCache`.** A new unit struct in
  `analysis::store::embedded::hup_cache` holds `lookup_odds`; the name did not
  change. The `HUP_CACHE` static stays where it is. The old free function
  still works for this release; see Deprecated.
- **The TDA rule primitives live on `Tda`.** The 5 crate-private functions
  in `casino::tda` (odd-chip order, chip split, seat distance, high card by
  suit) are now associated functions of a crate-private unit struct. They
  stay pure, so they are still tested without a table. No public API changed.
- **The snapshot card helpers live on `TableState`.** The 5 private free
  functions in `casino::table::snapshot` that turn cards into index strings
  and back are now private associated functions of `TableState`, the only
  type they serve. No public API changed.
- **The `DealEval` helpers live on `DealEval`.** The 3 private free
  functions in `play::stages::deal_eval` (the heads-up and multi-way reports,
  and the win/lose/draw to equity step) only served `DealEval::new`, so they
  moved into its `impl` block. No public API changed.
- **The `player_stats` helpers live on `PlayerStats`.** The 3 private free
  functions in `analysis::player_stats` (`ratio`, the postflop aggression
  sums, and the per-action counter step) are now private associated functions
  of `PlayerStats`, whose counters they read and fill. No public API changed.
- **The PokerBench seat helpers live on `PokerBenchScenario`.** The 2 private
  free functions in `pokerbench::scenario` (position to seat, and position to
  short name) only served `canonical_seating`, so they moved into its `impl`
  block. No public API changed.
- **The last private free functions live on the types they serve.** This
  closes the no-free-functions refactor. No public API changed:
  - `KuhnStrategy::best_response_value` and `eval_deal_policy` (now `&self`
    methods), in `games::kuhn`.
  - `TestData::fixture_player`, in `util::data`.
  - `PokerBenchAction::parse_chips` (crate-private), shared by the action
    parser and the loaders.
  - `StreetEquity::per_seat`, which was `street_equities_from_results`.
  - `TableEquity::default_seat_equity_ref`.
  - `ExploitTrainer::standard_normal`.
  - The serde helpers `Card::deserialize_card_index`,
    `Two::deserialize_two_index` and `EquityMode::default_samples`. Their
    `#[serde(...)]` attributes now name them as `"Type::name"`. The wire
    format did not change.
- **Breaking: `Cards::blanks` is removed**
  ([DEFECT_039](docs/defects/DEFECT_039_cards_is_dealt_and_contains.md)).
  A `Cards` is a set, so `blanks(n)` always made one blank. Use
  `BoxedCards::blanks(n)`, which holds `n`.
- **Breaking: `SolverCache` needs the `persistence` feature**
  ([DEFECT_038](docs/defects/DEFECT_038_solver_cache_in_the_lean_build.md)).
  It reads and writes files, but it was in the lean default build and the
  prelude since `0.15.0`, against the rule that file access sits behind
  `persistence`. Turn on `persistence` (or `full`) to keep using it.
- **Breaking: the equity engine's functions live on `EquityEngine`.** The free
  function `analysis::equity::compute` is now `EquityEngine::compute`, a unit
  struct that holds no state. `EquityRequest::compute` is unchanged. The
  engine's private helpers moved onto the same struct.
- **Breaking: `CfrVariant::Discounted` has a third field, `gamma`**
  ([DEFECT_030](docs/defects/DEFECT_030_dcfr_beta_discounts_the_strategy_sum.md)).
  The default is `Discounted { alpha: 1.5, beta: 0.0, gamma: 2.0 }`. `beta`
  now discounts negative regret, as in Brown & Sandholm (2019); it used to
  discount the strategy sum. Only `CfrPlus` floors regret at zero now, so
  `Vanilla` is vanilla CFR. The solver cache key includes `gamma`, so results
  cached by an older version are a miss and are solved again.

### Deprecated

- **`bot::preflop_equity::hup_equity_vs_range` and
  `bot::preflop_equity::preflop_equity`.** Use `PreflopEquity::hup_vs_range`
  and `PreflopEquity::compute`. The old functions call the new ones and give
  a compiler warning. They will be removed in the next minor release.
- **`bot::exploit::adjust_profile`, `scale_percentage` and
  `largest_active_opponent`.** Use `ExploitConfig::adjust_profile`,
  `Percentage::scaled` and `TableSnapshot::largest_active_opponent`. Same
  terms: the old functions call the new ones and will be removed in the next
  minor release.
- **`bot::draw_equity::outs_against` and `outs_equity`.** Use
  `DrawEquity::outs_against` and `DrawEquity::outs_equity`. Same terms as
  above.
- **`bot::range_model::combos_from_weighted`, `villain_range`,
  `villain_specs` and `villain_range_specs`.** Use `WeightedRange::to_combos`
  and the same names on `RangeModel`. Same terms as above.
- **`bot::hand_order::hand_ordering`, `range_of_width` and
  `derive_hand_ordering`.** Use `HandOrder::ordering`,
  `HandOrder::range_of_width` and `HandOrder::derive`. Same terms as above.
- **`bot::training::evaluator::default_field` and `evaluate`.** Use
  `Evaluator::default_field` and `Evaluator::evaluate`. Same terms as above.
- **`bot::training::encoding::encode`, `decode` and `ranges`.** Use
  `Encoding::encode`, `Encoding::decode` and `Encoding::ranges`. Same terms
  as above.
- **`analysis::store::bcm::binary_card_map::load_bc_rank_map` and
  `bc_rank_hashmap`.** Use `SevenFiveBCM::load_rank_map` and
  `SevenFiveBCM::rank_map`. Same terms as above.
- **`analysis::gto::solver_cache::cache_key`.** Use `SolverCache::cache_key`.
  Same terms as above.
- **`util::csv::distinct_shus_from_csv_as_masked_vec`.** Use
  `Masked::distinct_from_csv`. Same terms as above.
- **`pokerbench::score_action`.** Use `ActionScore::score`. Same terms as
  above.
- **`analysis::store::embedded::hup_cache::lookup_odds`.** Use
  `HupCache::lookup_odds`. Same terms as above.

### Fixed

- **`cargo clippy --no-default-features -- -D warnings` passes again.** The
  `TableSnapshot` lifetime is only used with `player-stats`, so clippy flagged
  it in the lean build. The lint is now allowed only when that feature is off.
- **A fold in the GTO solver now pays half the pot before the bet**
  ([DEFECT_029](docs/defects/DEFECT_029_solver_fold_pays_half_the_bet.md)).
  The fold terminal held `pot + bet`, so the folder also paid half of a bet it
  never called. The solver found the equilibrium of a different game, with
  folds punished and bluffs paid too much. An uncalled bet goes back to the
  bettor, so the fold terminal now holds `pot`.
- **DCFR averages the strategy as the paper does**
  ([DEFECT_030](docs/defects/DEFECT_030_dcfr_beta_discounts_the_strategy_sum.md)).
  With the default `beta = 0`, the strategy sum was halved every iteration, so
  the "average" strategy was in fact the last few iterations. The sum now gets
  `(t / (t + 1))^gamma`, so iteration `s` has weight in proportion to
  `s^gamma`. The discounts also act on finished iterations only; they were one
  iteration early.
- **Exploitability no longer lets the best response see the other hand**
  ([DEFECT_031](docs/defects/DEFECT_031_clairvoyant_exploitability.md)).
  `Solver::compute_exploitability` picked the best action for each pair of
  hands, so the responder knew the opponent's cards. The number could not
  reach zero, even at a true equilibrium. The best response now picks one
  action per node for each of its own hands, against all opponent hands that
  reach the node. On a hand-written equilibrium with a known answer it now
  reports 0, where it used to report 50 chips.
- **The `outs` setting no longer scores a made hand as a sure winner**
  ([DEFECT_032](docs/defects/DEFECT_032_outs_score_a_made_hand_as_the_nuts.md)).
  `outs_against` counted every card that kept the hero ahead of the range's
  median, without checking that the hero was behind. Bottom set got 47 outs,
  which the rule of four turned into 100% equity, so a bot with `outs: on`
  played any hand ahead of the median as the nuts. A hand already ahead now has
  0 outs and keeps its made-strength score.
- **Monte Carlo seeds 0 to 7 no longer give the same equity**
  ([DEFECT_033](docs/defects/DEFECT_033_small_monte_carlo_seeds_draw_the_same_samples.md)).
  Sample `i` was seeded with `seed ^ i`, which for a seed below 8 only
  reorders the same sample seeds. So seeds 0 to 7, including the default 0,
  drew the same samples. Sample seeds now step by the 64-bit golden ratio.
  Every seeded Monte Carlo result changes; exact enumeration does not.
- **`Five::is_straight` is false for paired hands**
  ([DEFECT_034](docs/defects/DEFECT_034_paired_hand_is_a_straight.md)).
  It checked only that the lowest and highest ranks were four apart, so
  `9 9 9 9 5` was a straight. It now also needs five different ranks.
  `is_straight_flush` is fixed with it. Hand ranking used lookup tables and
  was never affected.
- **`Card::from_str` rejects text after the card**
  ([DEFECT_035](docs/defects/DEFECT_035_card_parse_ignores_trailing_text.md)).
  It read a rank and a suit and dropped the rest, so `"AsKd"` parsed as the
  ace of spades and `Cards::from_str("AsKdQh")` as one card. Leftover
  characters are now `PKError::InvalidCardIndex`. Surrounding spaces are
  still trimmed.
- **Equal `Eval`s now have equal hashes**
  ([DEFECT_036](docs/defects/DEFECT_036_eval_hash_disagrees_with_eq.md)).
  `==` compares only the hand rank, so two royal flushes are equal, but the
  hash also used the five cards. A hash set or map keyed by `Eval` or
  `CaseEval` could miss a key or hold it twice. The hash now uses the hand
  rank only.
- **Equal `Cards` now have equal hashes**
  ([DEFECT_037](docs/defects/DEFECT_037_cards_hash_disagrees_with_eq.md)).
  `==` ignores order, but the hash followed it, so `A♠ K♠` and `K♠ A♠` were
  equal with different hashes. The hash now uses the `Bard` mask, one bit per
  card, which is the same in any order.
- **`Cards::is_dealt` checks for a blank, and `Cards::contains` no longer
  copies the set**
  ([DEFECT_039](docs/defects/DEFECT_039_cards_is_dealt_and_contains.md)).
  `is_dealt` always returned `true`. `contains` used the `Pile` default, which
  copies every card into a `Vec`, so `Cards::deck_minus` copied the set 52
  times. `contains` is now a direct set lookup with no allocation.

- **A six-low now beats a seven-low in Razz**
  ([DEFECT_026](docs/defects/DEFECT_026_razz_ladder_ordered_from_the_wrong_end.md)).
  The rank value of a Razz hand is the position of its `CaliforniaHandRank`
  variant, and the variants were declared lowest card first. Ace-to-five
  lowball reads the highest card first. So `7 4 3 2 A` scored 3 and beat
  `6 5 4 3 2` at 496, and 329 of 1,286 neighbouring unpaired lows were in the
  wrong order. The paired hands also counted the ace high, which made a pair of
  aces the worst pair instead of the best. The variants are now declared in
  canonical order: wheel = 1, `K Q J T 9` = 1,287, `A A 4 3 2` = 1,288,
  `K K K K Q` = 6,175. No names or signatures changed, but 6,171 of 6,175 Razz
  rank values did, so a stored Razz value from an older version uses the old
  ladder. A new test checks all 6,175 positions against an independent oracle
  of the rule. [DECON-03](docs/deconstruct/DECON-03_Lowball_Ranking.md) found
  the unpaired defect; its paired-band endpoints had copied the old code and are
  corrected too.
- **A short all-in sent as `Bet` or `Raise` no longer lowers the table bet**
  ([DEFECT_027](docs/defects/DEFECT_027_short_all_in_lowers_the_table_bet.md)).
  `Table::act_bet` and `Table::act_raise` set `table.bet` to the shove's amount
  even when it was below the bet already standing. After A raised to 400, a
  300-chip player who sent `Raise(300)` dropped the bet to 300. The next player
  then owed 300, but the betting round still measured 400, so
  `legal_actions` offered a `Check` that `act_check` rejected, and the hand
  could not go on. A shove that exactly covered the stack with a full raise
  also skipped the raise increment, so the next minimum re-raise was too small.
  Both methods now use the same all-in rules as `act_all_in`: the bet never
  goes down, and only a full raise re-opens the action and counts toward the
  raise cap.
- **A player who already acted can no longer shove over a short all-in**
  ([DEFECT_028](docs/defects/DEFECT_028_gated_player_can_shove_over_a_short_all_in.md)).
  TDA 2024 Rule 47-A lets that player only call or fold. The `DEFECT_010` fix
  refused the `Raise`, but in No-Limit `act_all_in` still committed the whole
  stack, a re-raise. A gated `AllIn` with more than the call behind is now a
  call. A stack that cannot cover the call still goes all-in for less.

## [0.15.5] - 2026-10-12

### Security

- **`SECURITY.md`** says how to report a vulnerability privately, through
  GitHub's advisory form, and which versions get fixes (0.15.x only).
- **CodeQL scanning** (`.github/workflows/codeql.yml`) now runs on every push
  to `main`, every PR, and weekly. It scans the Rust code and the workflow
  files without a build.
- **Workflow hardening.** Every third-party action is now pinned to a full
  commit hash with the version in a comment. A tag can be moved to new code; a
  hash cannot. Dependabot still updates the pins. `audit.yml` and `ci.yml` now
  give the `GITHUB_TOKEN` read-only access. `release.yml` grants
  `contents: write` only to the release job, not to the whole workflow.
- **OpenSSF Scorecard workflow** (`.github/workflows/scorecard.yml`) runs on
  push to `main`, weekly, and on branch-protection changes. It publishes the
  result to `api.securityscorecards.dev`, which serves the new **README
  badge**, and uploads the SARIF report to the Security tab.
- The new `.okf/processes/supply-chain-security.md` concept records the
  workflow rules above, so future workflow edits keep the pins and permissions.
- These changes come from an OpenSSF Scorecard run that scored the repo 4.5/10.
  They target the `Security-Policy`, `SAST`, `Pinned-Dependencies`, and
  `Token-Permissions` checks.

## [0.15.4] - 2026-10-08

### Added

- **`examples/two_tables.rs`**, a companion to the essay *Two Probabilities at
  One Table*. It replays The Hand (Negreanu's 6♠ 6♥ against Hansen's 5♦ 5♣)
  through both schools of probability. The frequentist half counts the deck:
  the exact heads-up chart beside Monte Carlo estimates with their standard
  errors, exact runout enumeration on every street, and the long-run EV of a
  river call. The Bayesian half tracks Daniel's belief about Gus's cards: a
  position chart as the prior (and why the GTO chart's zero on 55 can never
  move), blockers as conditioning, Bayes' rule applied to each of Gus's
  actions with a hand-written likelihood, and the same update done by the
  river CFR solver through `WeightedCombos::after_action`. The closing section
  scores Daniel's full house against the weighted posterior and against the
  equity engine's uniform sampling of the same range, then reruns the last
  update under a bluff-heavy read to show that the likelihood, not the
  frequencies, is what decided the call. Run with
  `cargo run --release --features full --example two_tables`.

## [0.15.3] - 2026-09-19

### Added

- **Cross-links from `DIARY_LINKED.md` to [fudd](https://github.com/ImperialBower/fudd)**,
  the predecessor pkcore was written to replace. An entry whose subject is a type
  fudd also carried now ends with a `fudd` link to the file holding the same idea
  over there, so a diary line can be read against both the pkcore commit that
  wrote it and the older code it was reacting to. fudd took `Rank`, `Suit` and
  `HandRank` from the `ckc-rs` crate rather than owning them, so those entries
  point at the fudd file that stands in for them. Links are pinned to fudd commit
  `9d20005` because that project is finished and its `main` should not be tracked
  live. Regenerate with `make diary-links`.

## [0.15.2] - 2026-09-19

### Added

- **`DIARY_LINKED.md`**, a copy of `DIARY.md` where every line links to the
  GitHub tree at the commit that wrote it, so each diary entry opens the repo as
  it was at that point. Regenerate it with `make diary-links`
  (`scripts/link_diary.py`). The script uses `git blame -C -C` to follow lines
  back through the diary's move out of `README.md`; a plain blame would credit
  most of the diary to that move.

## [0.15.1] - 2026-09-16

### Added

- **`# Domain` sections in rustdoc** on 219 public types and free functions.
  Each one names the item's role in the poker domain (value object,
  `consistency boundary (DDD: aggregate)` for `Table` and `PokerSession`,
  action, domain event, read model, cohesive mechanism, …) and the invariants
  the code keeps. They
  follow the `/dddocs` style and are checked by `check_dddocs.py`. Storage,
  I/O and terminal items have no role on purpose, because they are shell code.
  See [docs/KERNEL_ADR.md](docs/KERNEL_ADR.md).

## [0.15.0] - 2026-09-15

Fixes 1, 1a–1c, 2 and 8 of
[docs/KERNEL_PURITY_AUDIT.md](docs/audits/KERNEL_PURITY_AUDIT.md). pkcore is pure by
default: a plain `cargo add pkcore` compiles no format crate, file helper or
thread pool. The filesystem, console and embedded-chart code that was compiled
into every build is behind features, each with a pure twin. The kernel build
(`--no-default-features`) reads no OS randomness: everything that picked a
random id, shuffle or seed for you has a twin that takes it, core code uses only
the twins, and the random versions sit behind a new `entropy` feature that is
on by default.

### Added

- **`full` feature**, the umbrella: everything that was on by default in 0.14.0
  (`bot-profiles`, `hand-histories`, `player-stats`,
  `player-stats-persistence`, `equity`, `parallel`, `hup-charts`) plus `json`,
  `csv`, `persistence`, `terminal` and `entropy`. **Add
  `features = ["full"]` to keep the old behaviour.**
- **`entropy` feature**, in `default` and `full`. It turns on `rand`'s OS RNG,
  `uuid`'s `v4`, and on wasm `getrandom`'s JS backend. Without it the crate
  has no path to `getrandom` at all.
- **`persistence` feature** for the filesystem wrappers:
  `SolverResult::save`/`load`/`save_binary`/`load_binary`/`save_json`/`load_json`,
  `BotProfile::to_file`/`from_file`, `HandCollection::save`,
  `Pluribus::read_in_log` and `Nubificus::get_log_files`. Their pure twins stay
  always-on: `to_binary_bytes`/`from_binary_bytes`,
  `to_json_string`/`from_json_str`, `to_yaml_string`/`from_yaml_str`,
  `HandCollection::to_yaml`, and the new `Pluribus::parse_log`.
- **`json` feature** (`dep:serde_json`) for `SolverResult::to_json_string`,
  `from_json_str`, `save_json` and `load_json`. `debug-json` and `pokerbench`
  imply it. `serde_json` is no longer a required dependency.
- **`csv` feature** (`dep:csv`) for `SortedHeadsUp::generate_csv`/`read_csv`,
  `IndexCardMap::generate_csv` and the `util::csv` module. `store` and
  `pokerbench` imply it. `csv` is no longer a required dependency.
- **`Pluribus::parse_log(text)`**, the reading twin of `Pluribus::write_log`.
  `read_in_log` now reads the file and calls it.
- **Id-taking twins for every table constructor:** `Table::from_seats_with_id`,
  `nlh_from_seats_with_id`, `nlh_primed_with_id`,
  `limit_holdem_from_seats_with_id`, `plo_from_seats_with_id`,
  `stud_hi_from_seats_with_id`, `razz_from_seats_with_id`, and
  `Player::with_id`. Every `Table` and `Player` used to get a random v4 id from
  OS entropy, and the table wrote its id into the event log as `TableOpen`, so
  the same seats, seed and actions gave a different `Table` and event log each
  run. With fixed ids the same inputs now give an equal `Table`. The random-id
  constructors call these with `Uuid::new_v4()`.
- **RNG-taking twins for the shuffling drivers:** `Table::act_shuffle_deck_with`,
  `PokerSession::start_hand_with` and `PokerSession::run_hand_with`.
- `SimTable::DEFAULT_SEED` and `EquityOptions::DEFAULT_SEED` — what an unseeded
  sim or equity request uses without `entropy`.
- `tests/kernel_determinism.rs`, the one test target that builds without
  `entropy`, so the entropy-free kernel is exercised, not just compiled.

### Changed

- **Breaking: the default feature set is now `equity`, `player-stats`,
  `hup-charts` and `entropy`.** A plain `cargo add pkcore` gets the table
  engine, evaluation, equity, the stats aggregator and the heads-up chart, and
  no longer compiles a YAML parser (`serde_yaml_bw`), a thread pool (`rayon`),
  `serde_json` or `csv`. `bot-profiles`, `hand-histories`,
  `player-stats-persistence` and `parallel` left the default set.
- **Breaking: `BotDecider::decide_seeded` is now the required method.**
  `decide` and `on_new_hand` became provided methods (behind `entropy`) that
  call `decide_seeded` / `on_new_hand_with_rng` with the thread-local RNG.
  Implementors rename `decide` to `decide_seeded` and draw from the `rng`
  argument; an `on_new_hand` override moves to `on_new_hand_with_rng`. No
  sibling repo implements the trait.
- **Breaking: the console helpers need the `terminal` feature.**
  `Terminal::receive_cards`, `receive_cards_in_twos`, `receive_range`,
  `receive_usize`, `receive_usize_from` and `receive_x_cards` read stdin and
  print to stdout, and were compiled into every build. `Terminal::index_cleaner`
  (pure, used by the card parsers) and `random_happy`/`random_sad` stay
  available. The audit proposed gating the whole `util::terminal` module; that
  would have broken `Cards::from_str`, which uses `index_cleaner`.
- **Breaking: the embedded heads-up chart and everything that reads it need
  `hup-charts`.** `analysis::store::embedded::hup_cache`, `HUPResult::lookup`,
  `SortedHeadsUp::hup_result`, `Versus::hups_at_deal` and
  `bot::hand_order::derive_hand_ordering` used to compile without the feature
  and pulled the 15.8 MB chart into any binary that called them. `hup-charts`
  is on by default, so default users see no change.
- **Breaking, for users of the `persistence` wrappers:** add
  `features = ["persistence"]` (or `"full"`). Known sibling callers: `cardroom`
  (`BotProfile::from_file`) and `pkcore.py` (`Pluribus::read_in_log`).
- **Breaking, for `default-features = false` users only:** these need the
  `entropy` feature — `Player::new`, `Player::new_with_chips`,
  `Table::from_seats` and the six `*_from_seats` / `nlh_primed` constructors,
  `Cards::shuffle`/`shuffle_in_place`, `CardsCell::shuffle`/`shuffle_in_place`,
  `Deck::poker_cards_shuffled`, `Table::act_shuffle_deck`,
  `PokerSession::start_hand`/`run_hand`, `BotDecider::decide`/`on_new_hand`,
  `JokerDecider::new` and its `Default`, `From<String> for Seat`,
  `From<Vec<String>> for Seats`, and the whole `casino::dealer` module
  (`PokerSession` is the canonical driver). Known lean callers that will need
  `features = ["entropy"]` on upgrade: pkwasm, pkarena0-web, cardroom.
- **`DealEval::new` with two hands and no `hup-charts` uses the equity engine**
  (seeded Monte Carlo) instead of the chart. It used to read the chart whatever
  the features said.
- **`SimTable` always holds an RNG.** Unseeded, it is seeded once from the OS
  (with `entropy`) or from `DEFAULT_SEED` (without). It used to fall back to
  the thread-local RNG on every draw; results are equally random, and the seeded
  path is unchanged.
- **Replays name their players by the record, not at random.**
  `HandHistory::replay` gives each player their recorded `player_id`, or a UUID
  v5 of the name for a legacy record, and names the table by a UUID v5 of the
  hand id. `TryFrom<&Pluribus> for Table` does the same from the player names and
  the log line, so one player keeps one id across a whole Pluribus log. The
  `TestData` fixtures and the training evaluator use fixed ids. So the same
  record always replays to an equal `Table`.
- Without `entropy`: a seedless `EquityRequest` uses `DEFAULT_SEED`, the
  stats timestamp `SimTable` records is 0, and `Terminal::random_happy` /
  `random_sad` return a fixed face (as on wasm).
- `Table::default()` names its table with the nil id in the event log too; it
  used to log a random id and then set the field to nil.
- **`make check-purity` checks the default build as well as
  `--no-default-features`.** Both fail on `clap`, `structopt`, `csv` and
  `serde_json` (added to the hard list), and the `--no-default-features` build
  also fails on `getrandom`; the default build only warns on it, since
  `entropy` is on by default. "Pure by default" is now a gate, not a comment.
  The gate no longer watches `rand` or `postcard`: a seeded PRNG is pure, and
  `cardpack` needs `rand` non-optionally, so a ratchet on it could never shut.
- `make`, `make test`, `make clippy`, the docs build and the CI test, clippy,
  doc, pokerbench, optional-feature, marathon and variant-replay jobs now pass
  `--features full`, so they test what they tested before.
- `make test-kernel` runs the suite with `--features entropy` (it builds its
  tables with the random-id conveniences) and then `kernel_determinism` with no
  features. `make test-serial` adds `entropy`. `make check-features` checks
  `json`, `csv`, `persistence`, `hup-charts` and `terminal` on their own, each
  feature's lib without `entropy`, and its lib and tests with it. The CI
  no-default-features job calls `make test-kernel` and `make check-features`
  instead of inlining them.
- The examples and tests that call gated items now declare them in
  `required-features`, including `bot_selfplay`, `interactive_play*`,
  `bot_capability_bench`, `gto_solver`, `bcrepl`, `unum`, the `pluribus*`
  examples, `replay_consistency` and `heavy_tests`. Three `BotProfile` tests
  that check the `data/bots` YAML files now read the file themselves, so they
  still run without `persistence`.
- The standalone `perf/` crate builds its self-play table with fixed ids.

### Fixed

- `make generate-hups-bin` passes `--features store`. It had been broken since
  0.11.0 took `store` out of the defaults.

### Removed

- **`util::name::Name` and `NAMER`, and the `random_name_generator`
  dependency.** Nothing in pkcore or its sibling repos called them.
  `Name::generate_with` also put `rnglib::RNG` in a public signature. The crate
  pulled a CLI parser (`clap`), a second `rand` (0.8) and `getrandom` 0.2 into
  every build, including `--no-default-features`. The wasm-only `getrandom` 0.2
  pin, which existed to serve that `rand` 0.8, is gone too.
- **`Util::read_lines` and `Util::commentary_action_to`.** The first put a path
  in a public signature and was used once, by `read_in_log`; the second
  `println!`ed and had no callers.

`rand` stays a required dependency on purpose: `cardpack` needs it anyway, and
a seeded PRNG is pure. Only the OS entropy behind it moved behind `entropy`.

## [0.14.0] - 2026-09-13

### Changed

- **`cardpack` bumped from 0.6.9 to 0.11.1.** This is EPIC-84 Phase 0
  ([docs/epics/EPIC-84_Sealed_Table_Cardpack.md](docs/epics/EPIC-84_Sealed_Table_Cardpack.md)),
  unblocking the sealed-table work by consuming cardpack's shipped seal
  kernel instead of building one in pkcore. `src/bard.rs`'s `to_pile()`
  returns cardpack's `BasicPile`, which reaches pkcore's public API, so a
  dependency major-equivalent jump like this counts as a breaking change for
  any downstream crate pinned to `cardpack` 0.6.x, hence the minor bump. No
  pkcore source changes were needed — the `BasicPile` / `Pile` / `Standard52`
  surface `src/bard.rs` uses is unchanged between the two versions.

## [0.13.0] - 2026-09-13

### Removed

- **`TableManager` and `TableEvent` are gone.** Both were `#[deprecated]` since
  0.11.0 as a multi-table sketch with no hand-lifecycle gating and zero
  consumers ([docs/TECHNICAL_DEBT.md](docs/TECHNICAL_DEBT.md),
  [docs/BACKLOG.md](docs/BACKLOG.md)); removal was promised "one release
  after" the deprecation and had slipped through 0.12.0–0.12.5. `src/casino/manager.rs`
  is deleted along with its `pub mod manager;` declaration and its
  `TableManager` re-export from `pkcore::prelude`. Drive many tables by
  holding many `PokerSession`s instead — the same routing, plus the
  lifecycle guarantees `TableManager` never had. This is a breaking change,
  hence the minor bump: any `use pkcore::prelude::TableManager` or
  `pkcore::casino::manager::*` import no longer resolves.

## [0.12.5] - 2026-09-12

### Changed

- **`cargo clippy -- -Dclippy::all -Dclippy::pedantic` is clean** for the
  `lib`/`bins` targets (the same scope `make clippy` and CI check). Roughly
  8,500 numeric literals were reformatted with digit separators
  (`unreadable_literal`); `IntoIterator` was implemented for `&CaseEval`,
  `&CaseEvals`, `&Five`, `&Cards`, `&Seats`/`&mut Seats`, `&HandCollection`,
  `&HoleCards`/`HoleCards` (owned), and `&SeatHand` so their existing `iter`
  helpers satisfy `iter_without_into_iter`; `Twos::into_iter` and
  `HoleCards::into_iter` moved from inherent methods to real
  `IntoIterator` impls (`should_implement_trait`); and a handful of local
  bindings were renamed to resolve `similar_names` warnings. No behavior
  change.
- **`make ayce` now actually enforces the lints above.** `Cargo.toml`'s
  `[lints.clippy]` table explicitly allowed `iter_without_into_iter`,
  `should_implement_trait`, `similar_names`, and `unreadable_literal` — an
  explicit `allow` wins over the `RUSTFLAGS=-Dwarnings` that `ayce` exports,
  so `make ayce`/`make clippy` silently let all of the above back in. Those
  four are removed from the allow-list now that the codebase is clean for
  them, so a regression fails `make ayce` going forward.

## [0.12.4] - 2026-09-12

### Fixed

- **An all-in run-out now finishes and pays the pot**
  ([DEFECT_025](docs/defects/DEFECT_025_all_in_run_out_never_completes.md)).
  When every live seat was all-in, `Table::act()` dealt the turn, then stalled:
  the board stopped at four cards, `end_hand` never ran, and the pot was never
  paid. The cause was a `seats.reset_state_in_hand()` call after each street
  deal. `bring_it_in` already resets every seat that can still bet and keeps
  all-in seats all-in; the extra reset turned all-in seats back into
  `YetToAct` with no chips behind, so the table waited for actions nobody could
  take. The same call is gone from `Dealer::advance_street`, which had the
  same hole. `PokerSession` never made the call and was never affected.
- **Pluribus replay deals out the board after an all-in.** A log such as
  `...r10000c///` has no actions after the all-in call, so
  `Nubificus::play_hand` and `play_hand_display` used to stop with only the
  flop dealt. They now deal the remaining streets and settle. All 10,000
  corpus hands now finish, and every seat's final stack — winners included —
  matches the log. The 91 hands the EPIC-87 round-trip test used to count as
  stalled now round-trip too.

### Changed (behaviour)

- **`Dealer` no longer asks an all-in seat to act on later streets.** Before,
  after one player went all-in and another called with chips behind,
  `advance_street` reset both seats, so both were asked to check on every
  later street. Now betting is complete on each new street, and the caller
  calls `advance_street` once per street, then `end_hand`. This matches
  `PokerSession`.

## [0.12.3] - 2026-09-04

### Changed

- **`clippy.toml` now exempts tests from the `unwrap`/`expect` ban**
  (`allow-unwrap-in-tests`, `allow-expect-in-tests`). The ban is a library-code
  rule: a test that unwraps is asserting an expectation, and the resulting panic
  *is* the failure report, so the lint has nothing useful to say there. This
  became worth stating in 0.12.2, when the lints moved into `Cargo.toml`'s
  `[lints]` table and so began binding every target rather than only the lib.
  Measured against `cargo clippy --all-targets --features pokerbench`, the
  exemptions take the colocated `#[cfg(test)]` modules under `src/` to **zero**
  `unwrap_used`/`expect_used` warnings; what remains is 93 in `examples/`
  (not tests, and correctly still flagged), 27 in `tests/` helper functions that
  carry no `#[test]` attribute, and 2 in `benches/`. Nothing changes for the
  default `cargo clippy` run, which still builds only lib and bins.

## [0.12.2] - 2026-09-04

### Changed

- **Lint configuration moved from `src/lib.rs` to `Cargo.toml`.** The
  crate-level `#![warn(clippy::pedantic, clippy::unwrap_used,
  clippy::expect_used)]` and its companion `#![allow(...)]` list are now the
  `[lints.rust]` and `[lints.clippy]` tables in the manifest. The attribute form
  only bound the **lib** target, so the 48 examples, 16 integration tests and the
  bench target were never subject to the `unwrap`/`expect` ban or to pedantic;
  the manifest form binds every target in the package, which is what the rules
  were always meant to say. `clippy::pedantic` carries `priority = -1` so the
  individual allows still override the group. No warning that fires today
  changes: `cargo clippy` builds only lib and bins unless `--all-targets` is
  passed, so this is a like-for-like move that additionally covers the other
  targets the moment they are linted. The standalone `perf/` crate is a separate
  workspace and is unaffected.
- **`make clippy` no longer passes `-W clippy::pedantic`.** The flag duplicated
  the crate attribute and is now redundant against the manifest's `[lints]`.

## [0.12.1] - 2026-09-02

### Fixed

- **`preflop_charts: solver` ignored the profile's Monte Carlo budget.** The
  `Solver` path built its request with `EquityOptions::default()`, whose
  `max_samples` is **25,000** — 50x a profile asking for `equity: fast` with 500
  samples, and spent on the most frequent decision in a hand, since preflop has
  no board to narrow the runouts. A downstream tier bench that had been running
  in minutes did not finish in two hours. The budget now comes from the `equity`
  knob, exactly as `real_equity` does postflop: `fast { samples }` spends that
  many, `exact` spends 100,000 to match `EXACT_EQUITY_SAMPLES`, and `off` — legal,
  since `solver` runs without the engine knob — spends `DecisionConfig`'s own
  default of 2,000. Recorded in the [EPIC-39](docs/epics/EPIC-39_Decider_Range_Model.md)
  corrigendum 18.

## [0.12.0] - 2026-08-30

### Added

- **`hup-charts` cargo feature (default on).** Links `generated/hups.bin`, the
  15.8 MB embedded heads-up preflop chart that `preflop_charts: hup` reads.
  Default-on, so nothing changes for existing consumers. Turning it off removes
  `hup_equity_vs_range` from the public API and makes `preflop_charts: hup` fall
  back to the preflop frequency roll — the option exists for size-sensitive
  builds, WASM in particular. `preflop_charts: solver` needs no chart.

- **`bot::range_model` — villain range estimation ([EPIC-39](docs/epics/EPIC-39_Decider_Range_Model.md) Phases 1–2).**
  The decider can now model an opponent as a *range* instead of any two cards.
  Three new public functions:

  - `combos_from_weighted(&WeightedRange) -> Option<Combos>` flattens the
    existing position-range data into a `Combos` set.
  - `villain_range(&BotProfile, &TableSnapshot, usize) -> Option<Combos>`
    estimates what the villain at a given seat is representing.
  - `villain_specs(&BotProfile, &TableSnapshot) -> Vec<PlayerSpec>`
    (behind the `equity` feature) builds the per-villain specs the equity
    engine consumes.

  The estimate is derived from **position alone** — never from opponent
  identity — so EPIC-36's no-opponent-awareness constraint still holds.

- **`bot::hand_order` — a starting-hand ordering ([EPIC-39](docs/epics/EPIC-39_Decider_Range_Model.md) Phase 3a).**
  `hand_ordering()` returns the 169 canonical classes strongest-first, each
  scored by its **exact** equity against a uniformly random hand, derived from
  the embedded heads-up chart. `range_of_width(fraction)` returns the strongest
  share of hands as a `Combos`, nested so a wider range always contains a
  narrower one. The values are precomputed into `src/bot/hand_order_table.rs`
  by the new `export_hand_order` example, so nothing on the reads path opens
  the 15.8 MB chart — see below.

  This filled a real gap: `Combos::PERCENT_33` actually expands to **20.7%** of
  hands, `PERCENT_20` to 13.4%, and the widest range anywhere in the repo was
  21.6% — so there was no way to express a 45%-VPIP opponent.

- **`bot::draw_equity` — outs that mean something ([EPIC-39](docs/epics/EPIC-39_Decider_Range_Model.md) Phase 3b).**
  `outs_against` counts the hero's outs on a flop or turn **against a villain
  range**, and `outs_equity` converts a count with the rule of four and two. An
  out is a card that makes you *win*, not merely one that improves your hand, so
  the count depends on the range: the same holding shows more outs against a
  loose opponent than a tight one.

- **`bot::preflop_equity` — real preflop equity ([EPIC-39](docs/epics/EPIC-39_Decider_Range_Model.md) Phase 4).**
  The `preflop_charts` knob is no longer schema-only. Two new public functions:

  - `hup_equity_vs_range(&Two, &Combos) -> Option<f64>` averages the embedded
    heads-up chart over a range. Each entry enumerates all `C(48,5)` boards, so
    the per-matchup number is **exact**, and the table is **complete** — 812,175
    entries, every distinct heads-up preflop matchup.
  - `preflop_equity(&BotProfile, &TableSnapshot, &mut R) -> Option<f64>`
    dispatches on the knob: `Hup` reads the chart (heads-up only), `Solver` runs
    the equity engine against the villain ranges (any table size), `Off` returns
    `None`.

- **`bot::range_model::villain_range_specs`** — `villain_specs` without the
  `ranges` knob gate, for callers whose own knob already means "model villains
  as ranges".

### Changed (behaviour, opt-in only)

- **`equity` now sharpens against ranges when `ranges: position_aware` is set.**
  `real_equity` used to push `PlayerSpec::Random` for every villain. With the
  `ranges` knob on `position_aware` it pushes that villain's positional opening
  range instead, which materially moves postflop equity: ace-queen on a `2c 7d
  Jh` flop at a full six-max table drops from `0.149` against random hands to
  `0.061` against five opening ranges.

  **Profiles on the default `ranges: flat` are unchanged** — every villain is
  still `Random`, so no existing bot, bench or self-play result moves unless it
  opts in. A range that cannot be resolved falls back to `Random` rather than to
  an empty range, which the equity engine rejects.

- **Preflop hand strength stops being a coin flip when `preflop_charts` is set.**
  `hand_equity` returned exactly `1.0` or `0.0` preflop — a roll against the
  hand's frequency in an opening range, not an equity — and the decider compares
  that against `pot_odds * 2.0`. With the knob on it returns a real number, so a
  hand that always raised at `1.0` may now call at `0.62`. **Preflop play changes
  noticeably for profiles that opt in.** The default `Off` keeps the historical
  roll, and every failure path — not heads-up under `Hup`, no resolvable range,
  a non-NLHE hand, the `equity` feature absent — falls back to it too.

- **A villain's range now reflects observed play.** Once a seat has been seen
  for 30 hands (matching `ExploitConfig::min_hands_light`), its observed VPIP
  **replaces** the charted width: a 60% VPIP opponent is given the strongest 60%
  of starting hands, a 6% nit the strongest 6%. Below the gate, or with no
  `opponent_stats` attached, the position chart stands unchanged. This reads
  aggregate statistics only — never opponent identity — which is what EPIC-36's
  constraint permits and what `bot::exploit` already did.

- **`outs: on` rescues draws the proxy throws away.** The hand-rank proxy scores
  an open-ended straight draw at `0.0021` — below total air at `0.1635` — because
  a draw is not a made hand. With the knob on, hand strength becomes the better
  of the proxy and the draw equity, so a made hand keeps its score and a drawing
  hand stops being valued as though it had missed.

- **The 15.8 MB heads-up chart no longer lands in every consumer.** As first
  written, EPIC-39 made `generated/hups.bin` reachable two ways, and merely
  upgrading — with **every new knob still off** — grew the `pkarena0-web` WASM
  download from 478 KB to 3.84 MB brotli. It is now 498 KB — the whole feature
  set costs 20.3 KB compressed, 4.2%.

  `hand_order` only ever wanted 169 numbers from the chart, so they are now
  precomputed into a checked-in table by the new `export_hand_order` example;
  `derive_hand_ordering` stays the source of truth and `table_matches_the_chart`
  fails if the table drifts. `preflop_charts: hup` genuinely needs the chart and
  is selected by a *runtime* knob no linker can see past, so it moved behind the
  new default-on `hup-charts` feature. See EPIC-39 corrigendum 16.

- **`PreflopCharts::Solver` no longer means "solver charts".** It was specced
  for offline-generated GTO charts, which do not exist in this repo. Rather than
  leave a knob setting that silently does nothing, it now runs the equity engine
  against the villain ranges. The split is by table size: `Hup` is exact but
  strictly heads-up, `Solver` is sampled and works multi-way.

### Known limitations

Recorded in full in the EPIC-39 corrigendum:

- **`outs: on` is a no-op alongside `equity: fast` or `exact`.** Those paths
  enumerate runouts and already price draws, so a bonus on top would
  double-count. The knob acts on the proxy path (`equity: off`) only.
- **A read is one width for every position.** VPIP is a whole-table average, so
  a villain who opens tight under the gun and wide on the button is modelled at
  their average in both seats.
- **Multi-way, `outs` assumes one shared range.** The draw count is taken
  against the first active villain's range and applied to the pot as a whole.
- **Position, not action.** `TableSnapshot` carries no event log, so postflop
  the decider cannot tell who raised preflop. Every villain is given its
  position's `open_raise` range, which overstates a caller's strength.
- **Weights are flattened.** `PlayerSpec::Range` samples uniformly, so a combo
  at frequency `0.3` counts the same as one at `1.0`. Entries at frequency
  `0.0` are dropped.

## [0.11.0] - 2026-08-29

### Changed (breaking)

- **`store` and `terminal` are no longer default features.** A plain
  `cargo add pkcore` stopped building a **bundled C SQLite** (rusqlite + zstd)
  and termion — neither is needed to play poker. The six remaining defaults are
  all pure-compute or YAML. Consumers that want the storage or terminal layers
  now ask for them: `features = ["store"]`. `pkcore.js` and `pkcore.py` already
  did. (`MURATORI_AUDIT.md` checklist item 8 *partial* → **pass**.)

- **The combinatorics signatures return `impl Iterator`.** `Pile`'s
  `combinations_after`, `combinations_remaining`, `enumerate_after` and
  `enumerate_remaining`, plus `Cards::combinations`, `Deck::combinations` and
  `Outs::iter`, no longer name
  `itertools::Combinations<indexmap::set::IntoIter<Card>>` or
  `indexmap::map::Iter`; the `parallel`-gated `Pile::par_combinations_remaining`
  and `Cards::par_combinations` return `impl ParallelIterator`. **No third-party
  type remains in any public function signature** — implementing `Pile` no
  longer pins you to itertools 0.14 / indexmap 2 / rayon 1 semver.

  Semver-breaking on paper; 13 internal call sites and, verified across all 15
  repos that depend on pkcore, **zero** external ones. Possible because `Pile`
  is never used as `dyn Pile`, so RPITIT applies.

- **Removed `pub static FIVE_CARD_COMBOS` and `Deck::to_par_iter`.** Both leaked
  concrete itertools/rayon types and both had zero live callers anywhere — the
  only references to `FIVE_CARD_COMBOS` were commented out.

- **`TableManager` and `TableEvent` are `#[deprecated]`.** A multi-table sketch
  that never grew hand-lifecycle gating, with no consumers. Hold a
  `HashMap<Uuid, PokerSession>` instead, which gives the same routing plus the
  lifecycle guarantees it never had. Still exported, so existing code warns
  rather than fails; removal comes one release after this one.

### Changed (behaviour)

- **`Card` deserialization now rejects an index it cannot parse.** It used to
  return `Ok(0)` — a *blank card* — so a corrupt or truncated payload
  deserialized into a structurally valid board full of blanks instead of
  failing. `Table::restore` cannot be built on a codec with no way to say no.
  Anything reading malformed card strings and relying on the blank fallback now
  sees an error, which is the point.

  One string is still accepted that `Card::from_str` rejects: `"__"`, the form
  `Card::BLANK` writes itself as, now named by `Card::BLANK_INDEX`. That
  asymmetry was load-bearing and invisible — blanks only ever round-tripped
  *because* of the `Ok(0)` fallback, and an undealt seat is full of them. See
  EPIC-88's corrigendum.

- **`EquityOptions::max_samples` now defaults to 25,000, down from 100,000.**
  This is a **silent** change: nothing fails to compile, and every existing test
  sets the option explicitly, so callers who relied on the default now get a
  faster, less precise answer without being told. Read this line if you consume
  `analysis::equity`.

  Measured against full exact enumeration (Apple M1, release, 40 seeds,
  worst case over 2-seat and 6-seat requests):

  | `max_samples` | worst error | honestly displayable | 6-seat cost |
  |---|---|---|---|
  | 10,000 | ~1.2 pp | — | 89 ms |
  | **25,000 (new default)** | **~0.7 pp** | **whole percents** | **202 ms** |
  | 50,000 | ~0.5 pp | whole percents | 422 ms |
  | 100,000 (old default) | ~0.3 pp | one decimal place | 792 ms |

  The curve has no inflection — measured RMS tracks `sqrt(p(1-p)/n)` to within
  4% at every size — so the default is a promise about precision, not a tuned
  optimum: every 4× cut in samples doubles the error. 100,000 was the number
  that made a rendered decimal place real; 25,000 is the number that makes a
  whole percent real at a quarter of the cost. **If you render a decimal place,
  set `max_samples = 100_000` explicitly.**

  The old value was also equal to `exact_threshold`, which is a different knob —
  `exact_threshold` decides *whether* to sample, `max_samples` decides how hard.
  They are no longer equal, and the docs now say so. `default_options_are_pinned`
  guards both against silent drift.

### Added

- **`Table::showdown` and `Table::audit_chip_total`** — the fine tier under
  `Table::end_hand`, which is now literally `showdown()` + `reset()` +
  `audit_chip_total()`. `showdown()` awards the pot and stops there, leaving
  the board, the hole cards and the phase untouched, so a spectator UI can
  render the result *before* the table resets. Previously the only way to see
  that state was to `clone` the whole `Table` and diff it.
  ([MURATORI_AUDIT.md](docs/audits/REUSABILITY_AUDIT.md) recommendation 3 — granularity
  4/5 → 5/5.) Use one tier or the other: `showdown()` zeroes the pot, so a
  following `end_hand()` would resolve an empty one.

- **`Table::snapshot` / `Table::restore` and `PokerSession::snapshot` /
  `PokerSession::restore`** — a live, mid-hand table now writes down to compact
  `postcard` bytes and comes back **byte-identical**
  ([EPIC-88](docs/epics/EPIC-88_Table_Snapshot.md)). This closes the finding
  `MURATORI_AUDIT.md` has carried since 0.3.2: *the game state cannot be written
  down*. A hand interrupted mid-street and resumed from bytes produces the same
  `Winnings` as one played straight through, so a service that must survive a
  restart no longer keeps a second hand-maintained copy of the truth.
  **Retention 3/5 → 4/5.**

  The wire shape is a `TableState` / `SessionState` DTO
  (`src/casino/table/snapshot.rs`), deliberately **not** `#[derive(Serialize)]`
  on `Table`: that would freeze the engine's 21 public fields into a format
  snapshots outlive. Also public: `SeatState`, `BettingState`,
  `SNAPSHOT_VERSION`, and `PKError::{SnapshotCorrupt, SnapshotVersion}`.
  `PlayerAction` and `ForcedBets` gained serde derives.

  **Snapshot bytes carry the undealt deck — the future of the hand.** Store them
  in the host's private storage; never send one to a player or a spectator. Use
  `PokerSession::view` for anything a person may see.

  20 tests cover it: byte-identical mid-hand round-trip, mid-street resume
  against an uninterrupted control, deck order, blank seat slots, stud up-card
  visibility, all five variants, determinism, and a `PKError` — never a
  half-built table — for garbage bytes, an unknown version tag, or an
  unparseable card.

- **A `parallel` feature** (on by default) gating every `rayon` entry point:
  `Pile::par_combinations_remaining`, `Cards::par_combinations`,
  `Deck::par_iter` / `to_par_iter`, `HoleCards::bcm_rayon_case_evals`,
  `Twos::bcm_rayon_case_evals`, and the multi-threaded drivers inside
  `analysis::equity`, `analysis::range_equity` and `TurnEval`.

  **The reason is WASM, not tidiness.** `analysis::equity::compute` called
  `par_bridge()` and `into_par_iter()` with no `wasm32` guard, and rayon shipped
  in the wasm32-unknown-unknown build — a browser has no threads to spawn, so
  that build linked a thread pool that could never run, and the failure would
  have surfaced at runtime in the browser rather than at compile time. Nothing
  triggers it today (no web consumer calls `compute` yet), so this closes a trap
  rather than a live bug. Browser consumers should now depend on pkcore with
  `default-features = false` and omit `parallel`; `pkarena0-web` already does.

  With the feature off, `rayon` and `rayon-core` leave the dependency tree
  entirely — verified by `cargo tree --no-default-features -i rayon`, which now
  prints nothing on both the host and wasm32 targets — and every rayon type
  leaves the public API. That is what lets a downstream type implement `Pile`
  without pulling in a thread pool, which was the actual Muratori complaint.
  The supply-chain saving is small and worth stating honestly: 120 → 118 crates,
  because `crossbeam-*` stays via `cardpack → fluent-templates → ignore` and
  `either` via `itertools`.

  Serial and parallel arms share one definition of the work each item does — the
  closure is named once and only the driver line differs — so **results are
  identical**, only slower. Measured on an Apple M1 (8 cores), release, idle:
  about **3×** across the hero paths — exact flop 3.1 ms vs 8.8 ms, exact
  pre-flop 5.19 s vs 16.15 s, 100k-sample Monte Carlo 275 ms vs 1.03 s (2 seats)
  and 1.12 s vs 3.15 s (6 seats). Not 8×, because half the M1's cores are
  efficiency cores and the exact paths bridge a single `Combinations` iterator,
  leaving the generator serial. The crate docs now carry that table plus
  `max_samples` budgeting for browser builds, which get the serial column
  whether or not they link rayon: a default 100,000-sample pre-flop call is
  ~1 s serially, a visible UI stall, and 10,000 samples buys ~100 ms at about
  half a percentage point of sampling error. `exact_enumerate__counts_are_identical_serial_or_parallel`
  pins the exact integer win/tie counts of a 990-runout enumeration; a new
  `make test-serial` target runs the suite with `parallel` off so the serial arms
  are executed rather than merely type-checked, and it is wired into `make ayce`.

- **`src/casino/mod.rs` rewritten from a driver list into a tier map.** It now
  documents **Tier 1** (`Table` — the engine and the `act_*` primitives) and
  **Tier 2** (`PokerSession` canonical, `Dealer` the explicit-street wrapper),
  with a table per driver naming exactly what each call composes — checked
  against the bodies, e.g. `Dealer::advance_street` = an `is_betting_complete`
  guard + `Table::bring_it_in`. Three unlabelled siblings became one engine and
  two documented wrappers. (**Redundancy 4/5 → 5/5.**)

  `Dealer` was documented rather than retired on purpose: `pkcore.js` drives 13
  of its methods and `pkcore.py` imports `Dealer`, `DealerError` and
  `DealerAction`, so retiring it would break the Node and Python bindings whose
  own downstream users are not visible from this repo.

- **A module header for `casino`** naming the canonical driver. `src/casino/mod.rs`
  was fourteen `pub mod` lines with no documentation, behind which sat three
  public drivers — `PokerSession`, `Dealer`, `TableManager` — with three action
  vocabularies and two error types and nothing saying which to start with. It
  now carries a comparison table stating that `PokerSession` is canonical, what
  each of the other two is for, and that moving a call site between them is a
  rewrite rather than a swap. `TableManager` gets the module and item docs it
  never had, including that it is a multi-table sketch with no hand-lifecycle
  gating of its own. ([MURATORI_AUDIT.md](docs/audits/REUSABILITY_AUDIT.md)
  recommendation 2 — redundancy 3/5 → 4/5.)

### Changed

- **The kernel purity gate now blocks `serde_yaml_bw` and `rayon`.**
  `make check-purity` used to announce on success that *"serde_yaml_bw remains
  via pkstate — documented ceiling"*. Both the dependency and the ceiling are
  gone: dropping `pkstate` from `Cargo.toml` closed the transitive edge, and
  `cargo tree --no-default-features -e normal | grep -c serde_yaml_bw` returns 0.
  The gate was telling integrators something false about the crate's purity, and
  it had never actually checked for the parser it was excusing. Both crates are
  now in the gate's pattern, so a future first-party edge fails CI instead of
  being rediscovered by the next audit.

- **`make check-wasm` now checks two configurations**: the default build, and
  the one browser consumers are told to use (`--no-default-features` without
  `parallel`). They fail differently, and only the second proves a wasm target
  never links a rayon thread pool it has no threads to run.

- **`make ayce` gained `test-serial` and `check-wasm`.** `check-features` only
  type-checked the no-`parallel` configuration; nothing ever ran it.

- `docs/MURATORI_AUDIT.md` refreshed against 0.10.0. Coupling moves 3/5 → 4/5
  and practical-checklist item 8 *fail* → *partial*, both because the
  `pkcore → pkstate → serde_yaml_bw` edge is gone and `casino::session` is no
  longer gated on `bot-profiles`. Two recommendations from the 0.8.2 run are
  void: `pkstate` is no longer a dependency, so there is no external state type
  left to write `TryFrom<&PKState> for Table` against. Retention stays 3/5 —
  the new `TryFrom<&Pluribus> for Table` is a real read-back direction, but it
  declines a mid-hand table and forces `STARTING_STACK`, so a live table still
  cannot be written down and resumed.

## [0.10.0] - 2026-08-29

### Added

- **Pluribus-format hand export** — `pkcore` can now *write* the Pluribus log
  format it has always been able to read
  ([EPIC-87](docs/epics/EPIC-87_Pluribus_Export.md)). A new `Unumable` trait
  (*e pluribus unum*) is the write half of `Plurable`, with implementations for
  `Card`, `Two`, `Three`, `Four`, `Five`, `HoleCards`, `Board`, `PluribusEvent`
  and `Pluribus`. `Pluribus::write_log` renders a whole log file — four header
  lines and one `STATE:` line per hand — as a `String`; `TryFrom<&Table> for
  Pluribus` rebuilds the line a finished hand would have produced, inverting
  the cumulative-amount conversion that `DEFECT_021` got backwards. All of it
  is pure formatting: no new dependency, no new feature flag, and no I/O in the
  kernel — `examples/unum.rs` owns the only `fs::write`.

  The point of the writer is that it turns the 10,000-hand corpus into a
  regression suite. `tests/heavy_tests.rs` now round-trips every archived hand
  and fails if the replay engine's behaviour changes.

- `Pluribus::divider_hypothesis`, which reconstructs the `/` betting-round
  dividers from the flat action sequence and the player count alone.

### Changed

- The note at `Pluribus::parse_all_rounds` is rewritten from theory to finding.
  It used to read *"I have a theory that the divider between rounds isn't
  needed"*; EPIC-87 tested it, and `divider_hypothesis` agrees with a full
  table re-simulation on **all 10,000 corpus hands**. The dividers are
  redundant. The one wrinkle the original note did not anticipate: an all-in
  run-out terminates its remaining rounds with no action in them at all, so
  `r10000c///` is a real line, and the reconstruction has to add those trailing
  dividers from the fact that two players are still live when the actions run
  out.

### Known limitations

Both are named and asserted rather than silently filtered, and between them
they account for **every** hand that does not round-trip — there is no
unexplained residue.

- **Hole-card order within a player does not round-trip.** `Two` normalizes its
  two cards high-to-low, because `As8s` and `8sAs` are the same hand and must
  compare equal. 98.4% of corpus hands log at least one player low-card-first,
  so the byte-exact oracle is a canonicalized line rather than the raw one.
  Player boundaries, board, actions and payoffs are all exact.

- **Eight half-chip split pots.** `Pluribus.winnings` stays `Vec<isize>` in
  whole chips, so hands whose payoff field reads `112.5` cannot round-trip.
  Taken deliberately (EPIC-87 Design option 3) over changing the units of a
  public field; the eight hands are excluded by name in `HALF_CHIP_HANDS`.

- **92 all-in run-outs the engine cannot finish**
  ([DEFECT_025](docs/defects/DEFECT_025_all_in_run_out_never_completes.md)).
  Surfaced, not caused, by this work: when every remaining player is all-in, `Table` deals one more
  street and then stalls — `is_game_over` wants `is_last_street`, the board
  never reaches five cards, and the pot is never awarded. Tier 2 detects these
  by chip conservation and asserts the count, so a fix shows up as the number
  going down.

## [0.9.1] - 2026-08-28

### Added

- `PKError::TableNotFound`, returned when a `TableManager` event names a table
  the manager does not hold. The enum is `#[non_exhaustive]`, so the new
  variant is not a breaking change for downstream `match` arms.

### Fixed

- **`bot::hand_order` scored weak hands far too high.** The ordering keyed the
  embedded chart with its own higher/lower comparison instead of the
  `SortedHeadsUp` order the chart is actually keyed by. Disagreeing keys missed
  and were skipped, so the average was built from part of the field: `72o`
  resolved only 820 of its 1,225 matchups and read `0.3845` where the true value
  is `0.3469`; `KK` read `0.8372` against `0.8205`. Since the skipped matchups
  were mostly losses, the error grew as hands got weaker — exactly where a VPIP
  read needs the ordering to be right. Now routed through `HUPResult::lookup`,
  which owns the sorting, and `equity_vs_field` returns nothing at all rather
  than a partial average. Verified against the equity engine on four hands.


- `Dealer::start_hand` printed the entire table to stdout on every hand
  (`println!("Dealer.start_hand() called. ...")`). Library code must not write
  to stdout: the dump appeared in any host process that ran a hand, including
  the Python and Node bindings, where it is unavoidable noise a caller cannot
  switch off. The line is removed; nothing else about `start_hand` changes, and
  the same information is already available through
  `Dealer::event_log` and `Table`'s `Display`. Found while building the Node
  binding ([EPIC-85](docs/epics/EPIC-85_Node_Bindings.md)).

- `TableManager::handle_event` matched every event with
  `if let Some(table) = self.tables.get_mut(&table_id)`, so an event queued
  against an unknown table id was dropped and `process_events` still returned
  `Ok(())`. The manager did nothing and reported success — the same swallowed-
  error shape as `DEFECT_020`/`DEFECT_024`. Lookup now goes through a
  `table_mut` helper that returns `PKError::TableNotFound`, so a stale or wrong
  table id surfaces at the caller instead of vanishing.

- `Nubificus::boop` discarded the `Result` of `Nubificus::ff`, so a Pluribus
  replay the table rejected still returned `Ok(())` and the caller stepped on
  to the next action against a table that had drifted out of sync with its log.
  This is the last of the swallowed-error family `DEFECT_020` opened
  ([DEFECT_024](docs/defects/DEFECT_024_boop_swallows_replay_error.md)). `boop`
  now propagates, and it consumes the action from `queue` only after the table
  accepts it, so a rejected action stays at the front for inspection.
  `examples/pluripop.rs` is the only caller; a stepped replay that used to run
  on silently now stops at the action that failed.

### Changed

- `casino::session` (`PokerSession`, `SessionStep`, `SessionView`, `SeatView`)
  is no longer gated behind the `bot-profiles` feature, in `casino::mod`, in
  `prelude`, and in the `tda_conformance` test suite. The gate was vestigial:
  `bot-profiles` only adds `serde_yaml_bw`, and the session runner never
  serializes to YAML — it depends on `Table`, `PlayerAction` and `serde`, all
  of which are unconditional. The multi-hand runner is now part of the bare
  domain kernel and builds under `--no-default-features`, and
  `tda_conformance::stud_full_table_runs_to_showdown` runs bare with the rest
  of the harness. Purely additive for existing callers.

- The five public fallible methods on `analysis::nubibus::Nubificus` —
  `boop`, `ff`, `play_hand`, `play_hand_display` and `do_action` — now document
  what they actually fail on. Their `# Errors` sections were placeholders
  (`TODO: Fill in errors`, and `I'm not actually sure` on `boop`), so a caller
  had no way to know which `PKError` variants to expect from a Pluribus replay.
  `boop` is documented as it behaves: it discards the result of `ff`, so a
  diverged replay currently reads as success — the same swallowed-error shape
  `DEFECT_020` closed on `Nubificus::act`. Documentation only; no behaviour
  changed.

## [0.8.0] - 2026-08-24

### Removed

- **BREAKING: the entire `TableCelled` family is gone**
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 3). `casino::table::Table`
  is the only poker engine. Deleted: `casino::table_celled` (`TableCelled`,
  `GameState`, `SeatsCell`, `SeatCell`, the celled `Seat`, `Showdown`,
  `HandResult`, `TableLog`), `casino::player::Player`, and
  `casino::state::PlayerStateCell` — 6,654 lines across eight files. The
  matching prelude exports are gone with them.
  Replacements, one for one: `TableCelled` → `Table`; `SeatsCell` → `Seats`;
  `SeatCell` / celled `Seat` → `casino::table::Seat`; `casino::player::Player`
  → `casino::table::Player`; `TableLog` → the plain
  `Table::event_log: Vec<TableAction>`; `GameState` → `Table`'s public fields;
  `Showdown` / `HandResult` → `Table::end_hand` and `Winnings`.
  Two behaviours differ from the engine that went away, and both are `Table`
  being right where `TableCelled` was wrong:
  - Dealing starts **one seat left of the button**, not at it. Stacked decks
    written for the celled engine are one seat off.
  - `end_hand` clears `chips_in_play` on every seat. Post-hand commitments must
    be read as final stacks instead.
- `*.epub` from the published package. `scripts/build_epub.sh` writes
  `pkcore-vX.Y.Z.epub` to the repo root and the file is committed, so `cargo
  publish` packaged it. An epub is already zip-compressed, so it did not shrink
  in the `.crate`: it alone was ~8 MiB of a 12.8 MiB package against crates.io's
  10 MiB ceiling, and the upload died mid-stream with an HTTP/2 `STREAM_CLOSED`.
  The package is now ~5 MiB.
- `Nubificus::pop`, which printed `boop!` and returned an empty log. It had no
  callers.
- The EPIC-83 Phase 0 migration bridges — `From<&casino::player::Player>`,
  `Seat::from_seat_cell`, `From<&SeatsCell> for Seats` — now that the types
  they bridged from no longer exist.

### Added

- `From<&Seats> for Boxes` (`src/arrays/sliced.rs`) and `From<&Seats> for
  HoleCards` (`src/play/hole_cards.rs`), replacing the `SeatsCell` conversions.
  Both keep index `n` meaning seat `n`, empty seats included, so callers can
  still index by seat number.
- `TestData::the_hand_dealt_seats`, "The Hand" roster as a ready `Seats` ring.
- Doc examples on `casino::table::Player`'s state predicates — `is_active`,
  `is_all_in`, `is_in_hand`, `is_out`, `is_tapped_out`, `is_clear`, `has_bet` —
  which had neither doc test nor unit test.
- Thirteen tests ported from the retired celled suite, covering behaviour
  `Table` has and no `Table` test asserted
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 3d): the four
  dead-button / dead-small-blind cases (TDA 2024 Rule 32), `nlh_from_seats`
  leaving a full deck, `deal_card_to_seat`, dealing a second hand on a sparse
  ring, `end_hand` returning every card, bet and all-in out of turn, three
  side-pot hands run out street by street after a pre-flop all-in
  (`tests/split_pots.rs`), and `Seat::discard_cards`.

- Cross-family conversion bridges from the interior-mutable `TableCelled`
  types to the plain `Table` ones, so callers can be migrated one at a time
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 0):
  `From<&casino::player::Player> for casino::table::Player`,
  `Seat::from_seat_cell(&SeatCell, u8)`, and
  `From<&SeatsCell> for casino::table::Seats`.
  Seat conversion takes the ring index as an explicit argument rather than
  being a `From` impl: the celled `Seat` carries no seat number, but the plain
  one's `SeatHand` needs it, and defaulting it to `0` would mislabel every seat
  but the first — which would corrupt button and blind positions. These bridges
  are temporary and are removed together with `TableCelled` in Phase 3.
- Plain-family API the celled family already had, needed to move callers off
  `TableCelled` ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 1):
  `Seats::iter`, `Seats::iter_mut`, `Seats::assign`, `Seats::MAX_NUMBER_SEATS`,
  `Seat::new_with_cards`, and `impl Default for Table` (a six-handed NLHE table
  with 50/100 blinds). Unlike the Phase 0 bridges these are permanent.
- `Table::act_new_hand` and `Table::act_shuffle_deck`, ported from
  `TableCelled` (EPIC-83 Phase 1). `act_button_move` was not ported —
  `Table::button_up` already does the same thing.
- `TryFrom<&Table> for Game`, `TryFrom<&Table>` for `FlopEval` / `TurnEval` /
  `RiverEval`, and `From<&Table> for TableEquity`, alongside the existing
  celled conversions (EPIC-83 Phase 1).
- Street evaluation, commentary, and hand-setup methods on `Table`, ported from
  `TableCelled` ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 2):
  `eval_flop` / `eval_turn` / `eval_river` and their `_display` twins,
  `commentary_action_to` / `commentary_dump` / `commentary_last` /
  `commentary_last_player_action`, `get_seat_handle`, `is_betting_started`, and
  `nlh_primed` (a table whose deck is replaced by a known, stacked one).
  `Table::determine_betting_phase` became public. `Table` also gained `Eq` /
  `PartialEq`, which `TableCelled` already had.
- `TryFrom<&Pluribus> for Table` (`src/analysis/nubibus.rs`), so a Pluribus hand
  log rebuilds as a playable plain table. The fixed 10,000-chip stake is now
  named `Pluribus::STARTING_STACK` instead of an inline literal.
- `From<&Table>` / `From<Table>` for `pkstate::PKState`, in the new
  `casino::table::pkstate_interop` module — with the eight tests the celled
  conversion never had.
- `From<String> for casino::table::Seat` and `From<Vec<String>> for
  casino::table::Seats`, for building a ring from player names alone.
- `scripts/build_epub.sh` — builds `book.epub` from every markdown file in
  the repo (root files first, then everything under subfolders, excluding
  build/tool-state dirs like `target/`, `.git/`, `generated/`) via `pandoc`.
  Passes `--resource-path` covering every input file's own folder so
  pictures linked with relative paths (e.g. `docs/epics/*.md` pointing at
  `../files/*.png`) are found and packed into the book.

### Changed

- **BREAKING: `Dealer` now owns a `casino::table::Table` instead of a
  `TableCelled`** ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 1).
  Because the plain engine mutates through `&mut self` rather than through
  interior mutability, six methods changed from `&self` to `&mut self`:
  `seat_player`, `seat_player_at`, `remove_player`, `act`, `do_ready`, and
  `set_funded_players_to_yet_to_act`. Callers holding a shared `Dealer`
  reference across one of these calls will no longer compile — which is the
  point: those were exactly the aliased mutations the celled design allowed.
  `Dealer::seat_player` and `seat_player_at` now take a
  `casino::table::Player`, and `Dealer::event_log` returns `&[TableAction]`
  instead of `&TableLog`.
- **`Dealer::do_ready` now actually readies a folded player.** The celled
  engine routed the state change through `PlayerStateCell::set`, which silently
  refused the `Fold` → `Ready` transition and left the player folded while
  still returning `Ok`. The plain engine sets it, which is what the method
  says it does. Pinned by
  `do_ready_moves_a_folded_player_all_the_way_to_ready`.
- `TableManager` stores `Table` rather than `TableCelled`; `create_table` takes
  `Seats` (EPIC-83 Phase 1).
- `Nubificus` (the Pluribus log replayer) now drives a `casino::table::Table`.
  `play_hand`, `play_hand_display`, and `do_action` take `&mut self`, and
  `Nubificus::act` takes `&mut Table`
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md) Phase 2). All 30 replay
  tests pass unchanged in substance.
- **BREAKING: every `TestData` fixture returns plain types.**
  `the_hand_players`, `the_hand_seats`, `min_players`, `min_seats`,
  `four_seats` and `split_pot_table` now build `casino::table::{Seat, Table}`
  directly; `min_table` and `the_hand_table` return `Table`. The `_celled`
  and `_plain` twins are gone, along with `split_pot_table_with_blinds`,
  `preroll_split_pot_with_blinds`,
  `preroll_split_pot_with_blinds__to_completion`,
  `bb_folds_over_contribution_table` and `preroll_bb_folds_over_contribution`,
  whose only callers were celled tests.
- `Util::commentary_action_to` takes a `&Table`.
- `examples/game_state_demo.rs` reads state straight off `Table`'s public
  fields instead of through the celled-only `get_game_state()` / `GameState`
  wrapper.
- `examples/the_hand.rs` is now the `Table` version — the former
  `the_hand_no_cell.rs`, renamed into its place. `examples/table0.rs` drives a
  `Table`.
- `docs/analysis/ANALYSIS_TableCelled_vs_Table.md` is now a retrospective: the original
  analysis is kept intact, with a closing section on what the fork actually
  cost and why generics were not the way out. `docs/analysis/DIARY_TableCelled_RIP.md`
  gained the autopsy numbers, and the `.okf/` decision record was updated.

### Fixed

- **Stacked test decks now deal to the right seats on `Table`.** The two engines
  start dealing from different seats: `TableCelled` deals to the button first,
  while `Table` deals one seat to its left — which is the actual poker rule, so
  `Table` is the correct one. Every stacked fixture in `src/util/data.rs` had
  been written against the celled behaviour, so replaying one on `Table`
  rotated the whole hand by a seat. In "The Hand" that handed Daniel Negreanu
  the 5♦ 5♣ that Gus Hansen actually held, and with it the pot.
  `TestData::rotated_for_plain_deal` re-orders each dealing pass so both engines
  seat the same cards. Pinned by two new integration tests,
  `the_hand_completes_on_the_plain_table` and
  `the_hand_gus_wins_on_the_plain_table` (`tests/hands.rs`) — before these, no
  test asserted the winner of a complete hand on the plain engine at all.
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md))
- `tests/heavy_tests.rs` checks the Pluribus corpus again. It compared each
  seat's `chips_in_play` after the hand, but `Table::end_hand` clears that when
  it resets for the next hand — so its "nothing to compare" guard would have
  fired on every completed hand, silently checking nothing. Hands the replay
  resolves now have every seat's final stack compared against the log's
  payoffs, winners included; hands the replay leaves unfinished keep the older
  losing-seat commitment check.
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md))
- **`Pluribus` no longer reads a split-pot payoff as zero.** The corpus records
  chopped pots to half a chip (`112.5`), and `parse_isizes` used a bare
  `isize` parse with an `unwrap_or(0)` fallback, so a player who won 112.5
  was recorded as having broken even. It now falls back to the integer part,
  truncating toward zero.
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md))
- `Nubificus::do_action` no longer prints the whole table to stdout on every
  street change during a non-display replay. The three `println!` calls were
  outside the `display` guard, so batch replays such as the 10,000-hand
  corpus test spewed three table renderings per hand.
  ([EPIC-83](docs/epics/EPIC-83_Table_Decelled.md))
- `Dealer::do_ready` actually readies a folded player; see **Changed**.

- `docs/epics/EPIC-06_Preflop.md` — `3dayslater.png` link was missing the
  `../` back up to `docs/files/`, so the picture never rendered anywhere,
  not just in the epub build.

## [0.7.0] - 2026-08-21

### Changed

- **BREAKING: `PokerSession::next_actor` returns `Result<Option<u8>, PKError>`**
  — the leftover from
  [DEFECT_019](docs/defects/DEFECT_019_next_step_swallows_advance_street_error.md).
  It collapsed a failed street advance to `None`, which every caller reads as
  "hand over": the `while let Some(seat) = session.next_actor()` loop exits,
  `end_hand()` returns `ActionIsntFinished`, and the pot is stranded — the
  same wedge `next_step` had before it grew `SessionStep::Failed`. Only "no
  streets remain" is `Ok(None)` now; a dry deck surfaces as
  `Err(PKError::NotEnoughCards)`, and the caller unwinds with `abort_hand`.
  Loop callers become `while let Some(seat) = session.next_actor()? {`.
  Known downstream call sites: `pkpy` (`src/session.rs` wrapper),
  `pkarena0-web` (`src/lib.rs`, seven sites), `pkdealer`.

- **BREAKING: five more library panics became honest signatures** — the
  house-rule sweep `docs/TECHNICAL_DEBT.md` had queued since 2026-06-19.
  `KuhnCfr::train` returns `Result<(), PKError>` (four `expect()`s on
  provably-unreachable paths are now `?`); `Deck::get` returns `Option<Card>`
  instead of indexing out of bounds; `Terminal::receive_usize` returns
  `Result<usize, PKError>` with `PKError::InvalidIO` on a failed read, and
  the new `Terminal::receive_usize_from` takes any `BufRead` so it is
  testable; `HUPResult::from_sorted_heads_up` returns `Result` and the
  `From<&SortedHeadsUp>` impl is now `TryFrom`, both reporting the new
  `PKError::InconsistentWins` where an `assert_eq!` used to panic on
  asymmetric tie counts (reachable: the constructor accepts any `Wins`, and
  a three-way result makes the sides differ); and the `NAMER` static is a
  `LazyLock<Option<RNG>>`, with `Name::generate` falling back to
  `Name::FALLBACK` (`"Nameless Demon"`) instead of panicking on first use.
  Known downstream call site: `pkkuhn-web` `src/lib.rs` calls `train` twice.

- **`DEFECT_008` closed outright; D8-6 recorded as an accepted divergence**
  ([DEFECT_008](docs/defects/DEFECT_008_tda_2024_rules_compliance.md)). The
  fixed-limit raise cap at event-heads-up needs a multi-table event model that
  does not exist, so there is nothing to fix. Two stale "D8-4 remains open"
  lines in `DEFECT_008` and `DEFECT_012` now point at `DEFECT_013`, which
  fixed it. The 2023 `TODO DEFECT` marker on `Masked`
  (`src/arrays/matchups/masked.rs`) is replaced with a doc comment; its tests
  pass. No filed defect is open.

### Added

- **`make ayce` now runs the CI kernel job too** — new `make test-kernel`
  (`cargo test --no-default-features`) and `make check-features` (each
  feature compiled alone on top of `--no-default-features`), plus the
  existing `make check-purity`, are part of the gate. `ayce` ran with default
  features only, so a test written against a feature-gated impl passed it
  and failed only on GitHub.

- **Nine public methods that only panicked now work** — the "next sweep"
  [DEFECT_023](docs/defects/DEFECT_023_min_raise_tier_and_panicking_api.md)
  left behind. Each was a `pub` method whose whole body was
  `unimplemented!("…")` with a message saying what it *should* do; each now
  does it, with a unit test that was watched to fail first.
  `CardsCell::swap` (inherent and `Pile`) and `CardsCell::card_at` borrow the
  inner `Cards`; `Bard::swap` clears the card at that `DECK`-order index and
  sets the new one; `HoleCards::clean`, `SortedHeadsUp::clean` and
  `Board::clean` strip frequency bits from every card they hold;
  `Board::the_nuts` evaluates every two-card holding against the board and
  returns them strongest first; `Twos::percentage` counts the range's hands
  that fall inside a `Combo` (its doc example ran as `no_run` because it
  panicked — it runs now); `SevenFiveBCM::exists`, `insert_many` and
  `select_all` mirror the `HUPResult` store; and
  `TestData::deck_the_hand_dealable` is `Cards::deck_primed` over the dealable
  fixture. The `#[should_panic]` tests that pinned the old panics are
  replaced by tests of the behaviour.

### Fixed

- **`Cards::insert_at` no longer panics on an out-of-range index.** It
  delegated straight to `Vec::insert`; it now returns `false` for
  `index > len()`, the same channel it already used for a blank card.
  `index == len()` still appends.

- **`HUPResult::select_all` no longer `unwrap()`s the query.** A SQLite error
  mid-iteration returns the rows read so far instead of panicking, matching
  `SevenFiveBCM::select_all`.

- **`Cards::swap` no longer panics on an out-of-range index.** It delegated
  to `IndexSet::replace_index`, which panics rather than erring, so the
  `Option<Card>` return never got to say `None`. Found by the
  `CardsCell::swap` test above; guarded with a bounds check.

### Removed

- **`pkcore::play::actions` (`ActionTracker`, `Actor`, `PlayState`) and
  `pkcore::play::positions` (`Position6MaxPointer`)** — dead since the
  `casino::table` engine took over turn order. Nothing in the crate, the
  examples, the tests, or any sibling repo referenced them, and both carried
  unguarded indexing and a loop that does not terminate on degenerate input.

- **`docs/epics/EPIC-DEFECT-Minraise.md` and `docs/epics/EPIC-DEFECT-A_Preflop_Perf.md`**
  — a two-line title stub and a zero-byte file that `ls docs/epics | grep -v
  CLOSED` kept listing as open work. The min-raise rule the first named is
  enforced and tested by `DEFECT_007`, `DEFECT_010`, `DEFECT_015` and
  `DEFECT_023`; nothing records what the second was.

### Added

- **[`docs/releases/RELEASE_0.6.0.md`](docs/releases/RELEASE_0.6.0.md)** — release
  notes for `0.6.0`, written after the tag. Lists the six breaking signatures,
  the six behaviour-only changes, and the downstream repos that need edits.

## [0.6.0] - 2026-08-19

### Added

- **[EPIC-79b: The Sealed Deck](docs/epics/EPIC-79b_Sealed_Deck.md)** — a design doc,
  no code. `pkcore` cannot currently hold a card it does not know: `Card` is a
  transparent `u32`, `Cards` is a set that dedups by value, and
  `TableAction::Dealt` writes real hole cards into the public `Table::event_log`.
  The EPIC specifies a `CardSeal` trait whose key lives entirely in the caller,
  plus `SealedCard<S>` and a `SealedDeck<S>` that shuffles, cuts, burns and
  deals blind — because every one of those operations is a permutation, and a
  permutation needs no knowledge. Zero new dependencies; the crypto stays in
  `pkmental` under [EPIC-79a](docs/epics/EPIC-79a_Real_Cryptography_Backend.md). It
  builds the first of the three cross-cutting pkcore changes that
  [EPIC-79](docs/epics/EPIC-79_Mental_Poker.md) designed and never built.

### Changed

- **BREAKING (within the unreleased `0.6.0`): `SessionStep` gained a `Failed`
  variant and the stud constructors became fallible**
  ([DEFECT_018](docs/defects/DEFECT_018_stud_deck_exhaustion.md),
  [DEFECT_019](docs/defects/DEFECT_019_next_step_swallows_advance_street_error.md)).
  `SessionStep::Failed(PKError)` means every `match` on a `next_step()` result
  needs a new arm — that cost is the point, since the whole defect was that
  callers were never made to consider a mid-hand failure. `Table::stud_hi_from_seats`
  and `Table::razz_from_seats` now return `Result<Self, PKError>`, rejecting
  more than `Table::MAX_STUD_SEATS` (8) with the new `PKError::TooManyPlayers`.
  `SessionStep` is now exported from `prelude`, which previously carried
  `PokerSession` and `SessionView` but not the type `next_step` returns.

- **BREAKING (within the unreleased `0.6.0`): four public signatures changed to
  stop lying about failure**
  ([DEFECT_023](docs/defects/DEFECT_023_min_raise_tier_and_panicking_api.md)).
  `BettingStructure::min_raise_for_tier` now takes `big_blind` as its second
  argument; `TableAction::generate_player_loses` returns `Option<TableAction>`;
  `Shifter::shifts` returns `Result<Vec<HUPResult>, PKError>`; and the
  `TryFrom<Vec<Card>>` impls for `SevenFiveBCM` and `IndexCardMap` now return
  `Err(PKError::InvalidCardCount)` instead of `Ok(Self::default())` when the
  vector is neither 5 nor 7 cards. Callers of the first pass their table's big
  blind; callers of the last stop receiving all-zero records that look like
  real data.

- **All 66 `docs/EPIC-*.md` design docs moved to `docs/epics/`** — the `docs/`
  root was getting crowded with numbered EPICs alongside release notes,
  audits, and defect reports. Every internal hyperlink (README, ROADMAP,
  CHANGELOG, AI-BOM, `.okf/` bundle, and doc-comment references in
  `src/lib.rs`, `tests/tda_conformance.rs`, `examples/simple_suit_shift_example.rs`)
  was updated to the new path. No content changed, only location.

### Fixed

- **`stud_full_table_runs_to_showdown` no longer breaks the bare-kernel build**
  ([DEFECT_018](docs/defects/DEFECT_018_stud_deck_exhaustion.md)). The test used
  `PokerSession` and `SessionStep` from `prelude`, but `casino::session` is
  gated on `bot-profiles`, and `tests/tda_conformance.rs` carries no
  `required-features` on purpose — it is the conformance harness and must
  compile in the bare kernel. The test is now gated on `bot-profiles`
  individually, so the other 33 conformance tests keep running under
  `cargo test --no-default-features`.

- **Eight-handed Seven-Card Stud and Razz are playable**
  ([DEFECT_018](docs/defects/DEFECT_018_stud_deck_exhaustion.md)). Eight players
  need 56 cards for seven streets and the deck holds 52, so `deal_stud_street`
  ran dry on 7th street and the hand stalled with the whole field holding live
  cards. It now follows the standard rule: when the stub cannot serve everyone,
  the dealer turns a single face-up community card that every remaining player
  counts as their seventh. The stud and Razz showdown evaluators were gated on
  `seat.cards.is_dealt()`, false with six of seven slots filled, so both now
  build each hand from the seat's private cards plus the board. Nine-handed
  stud runs dry two streets earlier and no community card can rescue it, so the
  constructors reject it outright. Present unchanged in `0.2.1` through `0.5.0`;
  it was masked until `0.4.0` fixed bot raise legality, because illegal-raise
  rejections used to fold the field down before the deck ran out.

- **A failed deal is reported instead of being disguised as a finished hand**
  ([DEFECT_019](docs/defects/DEFECT_019_next_step_swallows_advance_street_error.md)).
  `PokerSession::next_step` collapsed every `advance_street` error into
  `SessionStep::HandComplete`, which wedged the caller: `next_step()` said
  complete, `is_hand_complete()` said false, `end_hand()` returned
  `ActionIsntFinished`, and the pot was stranded. Only "no streets remain" now
  ends a hand — tested with the new `Table::is_last_street()` helper extracted
  from `Table::is_game_over` — and everything else surfaces as
  `SessionStep::Failed(e)`. The new `PokerSession::abort_hand` (and
  `Table::abort_hand`) unwinds such a hand, returning every committed chip to
  the stack it came from, logging `TableAction::HandAborted`, and running the
  same chip audit `end_hand` does.

- **`min_raise_for_tier` no longer reports a zero minimum for No-Limit and
  Pot-Limit**
  ([DEFECT_023](docs/defects/DEFECT_023_min_raise_tier_and_panicking_api.md)).
  Its No-Limit / Pot-Limit fall-through called `min_raise(last_raise, 0)`, so on
  the first raise of a street — where there is no previous raise to match — it
  returned `0` and enforced no minimum at all. `casino::table::Table::min_raise`
  had been routing around it since EPIC-30 with a comment; the source is fixed
  now and the route-around is gone.

- **Four public methods that always panicked now return or report**
  ([DEFECT_023](docs/defects/DEFECT_023_min_raise_tier_and_panicking_api.md)).
  `SeatsCell::is_seat_all_in` was `unimplemented!()` for every occupied seat and
  is now implemented; `TableAction::generate_player_loses` mirrors a
  `PlayerWins` into a `PlayerLoses` and returns `None` for anything else;
  `HUPResult::insert_many` inserts each record and returns the count actually
  written; `Shifter::shifts` reports `PKError::NotImplemented` rather than
  panicking on a method still to be written.

- **Action after a re-raise goes to the correct seat**
  ([DEFECT_022](docs/defects/DEFECT_022_next_to_act_restarts_under_the_gun.md)).
  `next_to_act` restarted its scan under the gun on every call instead of moving
  clockwise from the seat that set the current bet level. The two rules agree
  until a re-raise leaves players owing chips on *both* sides of the raiser —
  from there the engine gave the action to a player who had already acted on
  that bet. Nothing errored: the hand completed and the pot balanced, only the
  order was wrong, so every later player acted on information they should not
  have had. Both table engines carried it (`casino::table_celled::TableCelled`
  and `casino::table::Table`); both are fixed. Seven of the ten thousand real
  Pluribus hands are affected, plus one recorded arena session in which a
  player's decision was materially changed — they faced a raise to 5900 instead
  of the 2333 that was actually standing when their turn came. `last_aggressor`
  is new public API on both `Seats` types, which is what makes the rule a named,
  testable concept rather than a loop's starting index.

- **Pluribus replay reads logged amounts as cumulative hand totals**
  ([DEFECT_021](docs/defects/DEFECT_021_pluribus_cumulative_amounts.md)). The
  logs record a raise as the player's running total for the whole hand;
  `act_bet` takes a per-street target. The logged number was passed straight
  through, so from the flop on each raiser was asked for their earlier-street
  chips a second time. 291 of the 10 000 corpus hands could not be replayed. The
  two readings coincide on the first street with action, which is the only shape
  the unit fixtures had.

- **`Nubificus::act` no longer discards every action `Result`**
  ([DEFECT_020](docs/defects/DEFECT_020_nubificus_act_discards_results.md)).
  `act_fold`, `act_call`, and `act_bet` were each called as `let _ = …` and the
  function returned `Ok(())` unconditionally, so a rejected action vanished and
  the replay carried on against a table that no longer matched the log. The
  10 000-hand corpus test asserted success against a call chain that could not
  report failure. Fixing this is what exposed DEFECT_021 and DEFECT_022; the
  corpus test now also compares every losing seat's committed chips against the
  payoff the log records for it, because a misrouted action is not an error and
  finishes cleanly.

- **`OmahaHigh::eval` now enforces Omaha's exactly-two-hole-cards rule**
  ([DEFECT_017](docs/defects/DEFECT_017_omaha_eval_two_card_rule.md)). It picked
  two hole cards and then handed seven cards to the unconstrained best-5-of-7
  evaluator, which is free to ignore both and play the board — legal in Hold'em,
  illegal in Omaha. A board holding a straight, flush, or quads that the player
  could not reach with two of their own cards was returned as their hand. `eval`
  now enumerates the 60 legal 2-from-hand + 3-from-board combinations through
  the existing `OmahaHigh::permutations`, so every result satisfies
  `OmahaHigh::is_valid`. The live showdown path was never affected — it already
  used `permutations` — but `examples/decon_dump.rs` generated the DECON-02
  golden vectors *for this very rule* through the broken function. Those vectors
  are regenerated, and a discriminating case (a board royal flush no hole card
  can reach) is added, since none of the three existing cases could tell the
  correct implementation from the broken one. The deprecated `Four::omaha_high`
  keeps the flaw and its doc comment no longer claims `OmahaHigh::eval` was
  always the sound alternative.

- **`SolverCache` no longer serves one solve's result for a different solve**
  ([DEFECT_016](docs/defects/DEFECT_016_solver_cache_key_omissions.md)).
  `cache_key` hashed the fields that describe the *spot* — ranges, board, bet
  sizings, effective stack, pot — but none of the three that decide how the spot
  is solved: `max_iterations`, `target_exploitability`, and `cfr_variant`. Two
  configs differing only in iteration count or update rule produced the same
  `u64`, so a request for a 100 000-iteration DCFR solve could be answered from
  disk with a 3-iteration vanilla-CFR result, reported as valid with its own
  (wrong) exploitability. All three are now hashed; `CfrVariant` gets a
  discriminant tag plus the IEEE-754 bit patterns of its `alpha` and `beta`
  exponents, since it cannot derive `Hash`. Existing cache entries written by
  `0.5.2` or earlier no longer match — they are a miss and a re-solve, not a
  wrong answer.

- **`TableCelled::act_raise` no longer underflows when a player goes all-in for
  less than the current bet** ([DEFECT_015](docs/defects/DEFECT_015_act_raise_all_in_underflow.md)).
  An all-in for less is always legal, so `act_raise` deliberately skips its
  minimum-raise pre-validation in that case — and that is exactly the case where
  `amount` is *below* `self.bet`. The increment was then computed with unchecked
  subtraction, which panicked in debug builds and wrapped to a value near
  `usize::MAX` in release, corrupting `min_raise()` for the rest of the street.
  It now uses `saturating_sub`, matching `Table::act_raise`.

  Clamping to zero is the correct answer and not merely the safe one:
  `set_raise_increment` ignores the value it is handed for an all-in seat, so an
  all-in for less leaves the street's raise increment where the last *full* raise
  put it — what TDA 2024 Rule 45 requires. Chip movement was never affected;
  `Player::act_bet_internal` already computed its own delta with `saturating_sub`.

  The two table implementations had drifted: the sibling `Table::act_raise` was
  given this same guard on 2026-08-15 by the
  [DEFECT_007](docs/defects/DEFECT_007_decider_subminimum_raise.md) fix, which did
  not touch `table_celled.rs`. `TableCelled` is exported from `prelude` and drives
  `Nubificus` log replay and the `tests/hands.rs` / `tests/split_pots.rs` suites,
  so the path is reachable by downstream callers.

## [0.5.0] - 2026-08-17

### Added

- **`Seats::count_occupied` and `Table::count_occupied_seats` — how many chairs
  have a player in them** (`DEFECT_014`). The count existed as a private helper
  on `Table`; it is now public on both types and sits next to `Seats::size`,
  which counts the chairs themselves. The two numbers diverge whenever a player
  is eliminated, and they drive different rules: blinds are derived from
  *positions* under the dead button of Rule 32, while the heads-up rules of
  34-B turn on the *head count*. Unlike `count_active_in_hand` it makes no
  judgement about the hand in progress — a folded or all-in player still
  occupies their seat.

- **`HandHistory::with_table_size` — record the physical chair count**
  ([DEFECT_014](docs/defects/DEFECT_014_replay_table_size.md)). `TableInfo.seats`
  is documented as the total seats at the table but was filled with the *player*
  count, giving one field two meanings and leaving the chair count unrecorded.
  It now means chairs and nothing else: `from_table_state` leaves it unset,
  because it receives a snapshot of the players rather than the table and cannot
  know, and callers that hold the table chain `.with_table_size(table.seats.size()
  as usize)` — the same fluent pattern as `with_variant` and
  `with_betting_structure`. Nothing is lost by the change: the head count is
  `players.len()` on a record, or the newly public `Table::count_occupied_seats`
  on a live table.

  `replay` treats a recorded size as a **lower bound** rather than as gospel.
  Hand histories written before this change carry the smaller player count in
  that field, so `max` discards it and the `DEFECT_014` inference still applies
  — every existing record replays exactly as before, and a new call site that
  forgets to record the size degrades to inference rather than to a wrong table.
  No behaviour changes today; what changes is that the chair count no longer has
  to be deduced, which is what a future rule keying on table geometry would
  need.

- **`Table::substantial_action` — TDA 2024 Rule 36**
  ([DEFECT_009](docs/defects/DEFECT_009_substantial_action_predicate.md)).
  Substantial action is the point in a betting round past which an error stops
  being correctable: two in-turn actions where at least one put chips in the
  pot, or any three in-turn actions. pkcore had no predicate for it at all,
  which left five further rules — 22, 34-A, 35-D, 52-A and 53-B, each of which
  governs a correction window — with no way to be implemented correctly. This
  change delivers the predicate and its tests only; the five rules it unblocks
  remain unimplemented and are each their own change.

  Two new public counters on `Table` back it: `actions_this_street` and
  `chip_actions_this_street`. They are deliberately kept separate from
  `raises_this_street`, which counts raises for the fixed-limit raise cap and
  can express neither clause of Rule 36 — merging them would couple the raise
  cap to five error-correction rules.

  Rule 36's exclusion of posted blinds falls out of where the counting happens:
  the six voluntary entry points share one choke point, renamed
  `record_voluntary_action`, and the forced-post paths (`act_forced_bets`,
  `act_antes`, `act_bring_in`) do not call it. Because that choke point sits
  after each entry point's turn guard, an action refused as out of turn never
  counts. **Interpretation, recorded as such:** Rule 36 names posted blinds and
  says nothing about the stud bring-in; the bring-in is excluded here on the
  grounds that it is structurally a forced post, and
  `stud_bring_in_is_not_substantial_action` pins that reading so a later one can
  find and challenge it.

### Fixed

- **A dead-button hand replayed with the wrong turn order**
  ([DEFECT_014](docs/defects/DEFECT_014_replay_table_size.md), TDA 2024 Rule
  32). `HandHistory::replay` sized its reconstructed table from the occupied
  seats and the button alone. Under a dead button the seat that *owes* the
  small blind can be empty and can sit past both — an 8-seat table with players
  through seat 6 and the button on seat 6 owes the small blind at seat 7. The
  rebuilt table held 7 seats, so `seat_offset_from_button` took its modulus
  against the wrong size and derived the small blind at seat 0. Both blinds and
  every player's turn shifted, and the first recorded voluntary action came
  back as `TableActionOutOfOrder`.

  The information was never missing from the record: `act_forced_bet_small_
  blind` logs `ForcedBetSmallBlind(sb, 0)` with the position even when the
  blind is dead, so the pre-flop action seats pin the table size. Replay now
  includes them when sizing the seat array. No recorded format changed and no
  existing hand history is invalidated — records that predate the dead button
  size identically, because for them no action seat exceeds the last occupied
  one.

  Caught by `bot_marathon`, which replays all 1000 hands it plays. Introduced
  by the dead button earlier in this same release and never shipped: before it,
  blinds walked to the next *occupied* seat, an answer that does not depend on
  the physical table size.

- **A live player paid a blind they did not owe — no dead button**
  ([DEFECT_013](docs/defects/DEFECT_013_dead_button.md), TDA 2024 Rule 32).
  Tournament play uses a dead button: the button advances by position and may
  land on a seat vacated by elimination, and a small blind whose position is
  empty is simply not posted. pkcore derived both blinds by walking to the next
  *occupied* seat — the cash-game moving-button convention — so a dead small
  blind could never occur and somebody always paid. Three consequences from one
  root: a different player posts, the pot is a small blind too large, and first
  action pre-flop sits on a different seat.

  The small blind is now derived by **position** and may name an empty seat, in
  which case `Table::is_small_blind_dead` is true and nothing is posted — the
  obligation is *not* passed to the next live player, which is the whole
  difference from the cash-game convention. The big blind walks from its
  position to the first live player and is never dead. Under-the-gun is derived
  from the big blind rather than counted from the button, so a dead small blind
  does not shift who acts first. `TableCelled` carries the identical fix.

  **Interpretation, recorded as such:** Rule 32 is one sentence and never spells
  out the mechanics. The dead-SB / live-BB asymmetry is read off Rule 54-B,
  which names a dead SB outright, and off the absence of any rule naming a dead
  BB — a hand with no big blind would have no bet to call. It is stated at the
  definition and pinned by tests so it can be challenged rather than
  rediscovered.

  This completes `DEFECT_012`: `Table::blind_shortfall` absorbs a dead blind
  through the same path it already used for a short one, with no special case,
  which makes **TDA 54-B Example 1** ("dead SB, BB posts 200 […] the pot-limit
  bet for first player to act is 700") reachable and green for the first time.

  With this, `tests/tda_conformance.rs` has **no ignored tests**: every
  reproducible finding of the TDA 2024 audit passes. Only D8-6 remains recorded
  and unreachable, pending a multi-table event model.

- **A short blind shrank the pre-flop pot-limit maximum**
  ([DEFECT_012](docs/defects/DEFECT_012_short_blind_pot_limit.md), TDA 2024 Rule
  54-B). Pre-flop, pot-limit calculations must assume full blinds were posted; a
  dead or short all-in blind does not reduce anyone's maximum bet. pkcore sized
  the ceiling from the chips that physically reached the pot, so in the TDA's own
  worked example — PLO 100/200 with a big blind that can only post 100 — the
  first player to act was offered 600 where the rule says 700, short by exactly
  the blind money that never got posted.

  The failure was one-directional and therefore silent: the engine only ever
  offered a maximum that was too *small*, so no illegal bet was accepted and
  nothing errored. A legal bet was simply missing from the menu, which is
  invisible to a suite that asserts offered actions are *accepted*.

  Half of Rule 54-B was already satisfied — the bet *to call* was already the
  full big blind regardless of a short post — so only the pot term moved.
  `Table::pot_limit_pot` is now the single source of the pot a pot-limit ceiling
  is sized against, backed by a new `Table::blind_shortfall` accumulated where
  the blinds are posted. It is gated on the pre-flop phase, because Rule 54-C
  requires later streets to use the actual pot; a test pins that boundary, since
  an ungated fix would inflate every post-flop maximum for the rest of the hand.

  `TableSnapshot` gains a matching `pot_limit_pot` field so the bots see the
  ceiling the engine enforces. It is deliberately separate from
  `TableSnapshot::pot`, which is the real pot and the one to use for pot odds —
  inflating that would tell a bot chips exist that do not. Carrying it
  precomputed rather than re-deriving it is the direct lesson of `DEFECT_010`,
  and an assertion now pins the agreement rather than assuming it.

- **The odd chip in a split pot went to the highest-numbered winning seat**
  ([DEFECT_011](docs/defects/DEFECT_011_odd_chip_button_order.md), TDA 2024 Rule
  20). When a pot cannot be divided evenly, Rule 20 names which tied winner takes
  the remainder: in board games the first seat left of the button, in stud and
  razz the high card by suit in the winning 5-card hand. pkcore consulted
  neither. `divvy_up` puts the remainder on the last shares and
  `CaseEval::winning_seats` returns seats in ascending order; each is correct
  alone, but composed they hard-coded "highest seat number takes the extra
  chip". The result was deterministic and button-independent, so it was right
  only by coincidence — a small, steady positional leak over a session, which is
  the reason the rule exists.

  Rule 20 now has one implementation, the new pure `casino::tda` module, called
  by the three payout sites in `Table` and the three in `TableCelled` — the
  defect was reachable through both showdown paths. `divvy_up` stays domain-free
  arithmetic and moved there unchanged; `tda::pair_shares` is what decides which
  seat each share belongs to. Multiple odd chips walk left from the button in
  order rather than piling onto one seat. `Table::tda_odd_chip_order` is the
  public, doc-tested entry point.

  **Case C (hi/lo split) is deliberately not implemented**, because it is
  unreachable: pkcore ships no hi/lo variant and `GameFamily` has no split-pot
  arm. It is documented where it would live. The stud reading — rank leads, suit
  breaks the tie, spades over hearts over diamonds over clubs — is an
  interpretation of "high card by suit" and is pinned by a test that swaps the
  two hands between seats, so an implementation reading seat numbers instead of
  cards fails.

- **A player who had already acted could re-raise a short all-in**
  ([DEFECT_010](docs/defects/DEFECT_010_reopen_gate.md), TDA 2024 Rule 47-A).
  An all-in totalling less than a full raise does not re-open the betting for a
  player who has already acted and is not now facing at least a full raise;
  that player may only call or fold. pkcore enforced the *sizing* half of Rule
  47-A correctly but had no *rights* half at all: `Table::raise_bounds`
  consulted only the per-street raise cap and the actor's stack, so it offered
  a raise the rules forbid. The offered amount was correctly sized, which is
  why the error never looked wrong in a hand history.

  The rule now has a single implementation, `Table::is_reopen_gated`, consulted
  by both `Table::raise_bounds` and `TableSnapshot`. It is scoped to no-limit
  and pot-limit, the only structures Rule 47-A names; fixed-limit keeps its own
  half-a-bet treatment. Rule 47-A's *cumulative* clause needs no special case:
  because a seat is measured against the bet level it last acted at rather than
  against the last individual all-in, two short all-ins that together make a
  full raise correctly do re-open. The big-blind option is unaffected — a
  posted blind is not an action.

- **`TableSnapshot::raise_bounds` could disagree with `Table::raise_bounds`.**
  It re-derived raise legality rather than delegating, while claiming in its
  own documentation that the two "agree by construction". Adding the Rule 47-A
  gate to the table alone left the bots seeing a raise the engine no longer
  advertised, which `tests/bot_action_legality.rs` caught. The 47-A condition
  is now carried in as the precomputed `TableSnapshot::reopen_gated` field
  rather than recomputed.

### Changed

- `Seat` gains a public field, `bet_level_when_last_acted`: the table-level bet
  immediately **after** that seat last voluntarily acted this street. Forced
  posts do not set it, and it is cleared with `PlayerState` at the street
  boundary. Construction via `Seat::new` and `Seat::default` is unaffected;
  code that builds a `Seat` by struct literal must add the field.
- `TableSnapshot` gains a public field, `reopen_gated`.
- Test `sub_min_all_in_does_not_reopen_min_raise` is renamed
  `sub_min_all_in_does_not_change_raise_increment`. It asserts that
  `raise_increment` is unchanged and never tested re-opening; the old name
  suggested Rule 47-A's rights gate was covered when it was not.
- **The three recorded pkarena0 sessions moved to `data/hands/legacy/`**, with a
  README explaining why. They were played under blinds derived by walking to the
  next occupied seat; TDA 2024 Rule 32 requires a dead button, which is
  `DEFECT_008` D8-4 and still open. 115 of their 133 hands have gaps in the
  seating, so replaying them after that fix will produce different blinds, pots
  and action order. They are kept as a record of what pkcore did at the version
  stamped in each file, not as a specification — versioning the blind-derivation
  behaviour was considered and rejected as a permanent engine cost for a
  one-time archive. `data/hands/the_hand.yaml` stayed put: it transcribes a real
  televised hand rather than pkcore output. `tests/pkarena0_session.rs` and
  `tests/hand_history_legacy_yaml.rs` follow the new paths; both assert format
  and replay mechanics rather than blind arithmetic.

- **`tests/tda_conformance.rs` now covers every reproducible finding of the TDA
  2024 audit.** Rule 36 was previously listed there as the one finding the
  harness could not hold — an absent predicate cannot be asserted against, so
  any test naming it failed to *compile* rather than to fail. Eleven Rule 36
  assertions join the conformant group: the rule's own clauses and its two
  stated counter-examples, the two reset boundaries, the turn guard, and the
  bring-in interpretation.

## [0.4.0] - 2026-08-16

### Fixed

- **`RuleBasedDecider` emitted illegal bets and raises**
  ([DEFECT_007](docs/defects/DEFECT_007_decider_subminimum_raise.md)). Two
  defects made `BotProfile::decide` return actions `Table::apply_action`
  rejects — so pkcore's own bots did not compose with `PokerSession::run_hand`,
  which propagates the failure with `?`.
  - `sized_raise_to` and `sized_bet_amount` clamped the result with
    `.min(state.my_chips)`. That is a **unit error**: `my_chips` is the stack
    *behind*, while a raise-to is measured against `current_bet`, which
    includes chips the actor already committed this street. The clamp both
    cancelled the legal-minimum floor (`PKError::InsufficientIncrement`) and
    under-shoved by the size of the posted blind. The floor was also wrong for
    Seven-Card Stud, which *completes* a bring-in rather than stepping over it.
  - Deciders could not honour the Fixed-Limit **raise cap**, because
    `TableSnapshot` did not carry the per-street raise count. A raise at exactly
    the minimum was still rejected once the cap was full.

  Both sizing functions now return `Option<usize>` and clamp into
  `TableSnapshot::raise_bounds()`; all eight call sites state explicitly what
  they do when no legal raise exists (all-in for a value raise, fold or check
  for a bluff, fall through otherwise).

- **`RuleBasedDecider` returned `Bet` where the rule is `Raise`**, on the
  big-blind option and anywhere else a standing bet was already matched. The
  decider branched on `to_call` ("do I owe chips") where the rule turns on
  `current_bet` ("is the betting open"); `Table::legal_actions` has always
  advertised `Raise` for that state. Unlike the two above, the engine *accepted*
  it, so no acceptance-based test could see it — but applying the same amount as
  a `Bet` rather than a `Raise` set `raise_increment` to the absolute amount
  instead of the delta (**doubling the next player's minimum re-raise**), skipped
  the per-street raise-cap count, and wrote the wrong verb to the event log,
  which replay then reproduced faithfully.

- **`SimTable` silently truncated long betting streets**
  ([DEFECT_004](docs/defects/DEFECT_004_exploit_smoke_flake.md)). `run_street`
  stopped after `bots.len() * 8` actions — 16 heads-up — and fell through with
  no return value and the street unfinished. Sixteen actions is ordinary
  deep-stacked poker: two bots raising each other roughly double the bet each
  time, so a 100-chip blind reaches millions inside the cap with the action
  still live. The table was left mid-raise and the *next* call,
  `bring_it_in()`, reported `PKError::ActionIsntFinished` — two steps from the
  cause, which is why this read as a rare non-deterministic flake for three
  months.

  `run_street` now returns `Result` and terminates on **progress** rather than
  on a count: every accepted action appends to the event log, so an iteration
  that leaves it unchanged is a genuine stall and errors at its source with the
  diagnostic attached. `MAX_STREET_ACTIONS` (10,000) remains only as a backstop
  against a pathological but advancing sequence, and reaching it is an error
  too. A seat with no registered bot — previously a `continue` that burned
  iterations and then fell through — now errors, because nobody can act and the
  street can never complete.

  Reproduced deterministically at 15 of the first 2,000 `SimTable::with_seed`
  seeds (0.75%), on all four streets, with zero chip-conservation failures. The
  three root causes the defect report suspected, all in the betting state
  machine, were wrong; `is_betting_complete()` was correct every time.

- **`Table::act_bet` recorded the wrong raise increment** when a bet already
  stood: it passed the absolute amount to `set_raise_increment` where
  `act_raise` passes the delta, and did not count the re-open toward the
  per-street raise cap. Identical behaviour for opening bets (`self.bet == 0`),
  the documented use; corrected for every other input. The latent half of the
  defect above, and a bug for any caller, not just pkcore's bots.

### Added

- **`TableSnapshot` betting-legality surface** — `my_committed()`,
  `my_total_chips()`, `min_raise_to()`, `max_raise_to()` and `raise_bounds()`,
  each mirroring its `Table` counterpart and derived from the same
  `BettingStructure` functions the engine validates against, so a decider and
  `Table::validate_raise` cannot disagree. `raise_bounds()` returning `None` is
  the single "no voluntary raise is legal" signal, whatever the reason.
- **`tests/sim_street_completion.rs`** — pins the 15 seeds that reproduced
  DEFECT_004, asserts chip conservation on each, and carries the full
  2,000-seed sweep as an `#[ignore]`d test to re-run after any change to the
  betting state machine or the sim's street loop.
- **`tests/bot_action_legality.rs`** — four regression harnesses (No-Limit,
  Pot-Limit, Fixed-Limit, Seven-Card Stud), 25 seeds × 120 hands each, that
  assert every `apply_action` result instead of absorbing failures, **and**
  check every `Bet`/`Raise` against the action *kind* `legal_actions`
  advertises. Acceptance alone is too weak a bar: the engine accepts a `Bet`
  where the rule is `Raise` and corrupts the betting ladder without erroring.

### Changed

- **BREAKING — `TableSnapshot::raises_this_street`** (new public field). Code
  that builds snapshots via `TableSnapshot::from_table` is unaffected;
  struct-literal construction must add the field. This is a source-breaking
  change to a public type, which is why this release is `0.4.0` and not a patch.
- **Every error-absorbing fallback removed** from the drivers, tests and
  examples that hid DEFECT_007 for three months: the AllIn/Check fallback in
  `tests/bot_marathon.rs` and in all five game families in
  `tests/replay_consistency.rs`, and `let _ = apply_action(...)` in
  `examples/bot_selfplay.rs`, `examples/interactive_play.rs` and
  `examples/player_stats_review.rs`. All now report the rejected action with
  `to_call` / `min_raise_to` / `raise_bounds` context.

### Known issues

- **Eight-handed Seven-Card Stud stalls.** Eight players need 56 cards for seven
  streets and a 52-card deck cannot supply them, so `end_hand` returns
  `PKError::ActionIsntFinished`. Real stud deals a shared community river card in
  this case. Seven seats and fewer are unaffected. Surfaced while extending the
  DEFECT_007 harness; a dealing gap, not a betting one, and not fixed here.

## [0.3.5] - 2026-08-14

Performance-harness release. **No public API or wire-format changes** — one
real hand-evaluation speedup, everything else is a standalone `perf/` crate
and test/doc reorganization.

### Added

- **Standalone `perf/` crate** — a cross-target performance harness (Criterion
  and Divan comparison benches, nano-band pure-kernel workloads, macro
  workloads for equity enumeration/Monte Carlo, 6-max bot self-play, and the
  CFR solver, plus a sweep-aware runner and report generator). Not part of
  the published `pkcore` crate; lives and builds independently.
- **Test-only heap-allocation probe** (`src/lib.rs`, `#[cfg(test)]` only) —
  a thread-local counting global allocator used to assert zero-allocation
  claims exactly instead of relying on flaky timing thresholds.

### Fixed

- **`is_dealt`/uniqueness checks on fixed-size card arrays (`Five`, `Six`,
  `Seven`, etc.) allocated on every call.** `Pile::are_unique` and
  `contains_blank` both called `to_vec()`, so every `hand_rank_value` paid
  two heap allocations before evaluating anything — `Seven::hand_rank_value`
  paid it 21 times. The array types now override both to compare over the
  backing `[Card; N]` directly. Five-card eval: 102.6 → 13.0 ns (7.9x).
  Seven-card eval: 2061.9 → 755.7 ns (2.7x). All workload checksums
  unchanged — this is a speed fix, not a behavior change.

### Changed

- **`docs/BUGFIX_short_blind_call_target.md` renamed to
  `docs/defects/DEFECT_001_BUGFIX_short_blind_call_target.md`**, as part of
  numbering defect reports sequentially under `docs/defects/`. Comment
  references in `src/casino/table.rs`, `src/casino/table/actions.rs`, and
  `src/casino/table_celled.rs` updated to match.
- **`tests/player_stats_consistency.rs` RNG seed pinned** — the test was
  observed failing in ~0.6% of unseeded runs (12/2000); documented as
  `docs/defects/DEFECT_006`.

## [0.3.4] - 2026-08-14

Documentation-only release. **No library API, behavior, or wire-format
changes.**

### Changed

- **EPIC-79 Mental Poker spike workspace consolidated** into
  `docs/files/mentalpoker/` — the `mp-toy`, `pkcore-mp`, `pktable`, and
  `tricktaking` crates now live together under one directory with their own
  `Cargo.toml`/`README.md` files, instead of loose files at the top level of
  `docs/files/mentalpoker/`.

## [0.3.3] - 2026-08-12

Documentation, packaging, and release-automation release. **No library API,
behavior, or wire-format changes** — the only source edit is a doc-comment
correction and the new example is additive, so existing consumers upgrade with no
work.

Releases are now automated: pushing a `vX.Y.Z` tag builds a GitHub Release
carrying this file's section for that version, the commit log since the previous
tag, and coverage measured on the tagged commit. A tag whose version has no
section here fails the release loudly rather than publishing thin notes — which
is why the previously missing `[0.3.1]` and `[0.3.2]` sections were written for
this release. Publishing to crates.io remains a deliberate manual `cargo publish`;
no automation touches the registry.

### Added

- **OKF knowledge bundle (`.okf/`)** — 25 concepts covering services, schemas, data
  assets, and pitfalls, including the Stud Hi and Razz rules. The directory is not
  in `Cargo.toml`'s `exclude` list, so it ships inside the published crate: a
  downstream consumer or agent gets the context without cloning the repository.
  A CI job (`make validate-okf`) runs a deterministic, non-LLM conformance check
  against the OKF v0.1 spec, so the bundle that ships is a valid one.
- **Security advisories are now scanned on pull requests**, not only on a weekly
  schedule and on pushes touching the Cargo manifests. Dependabot and fork PRs
  push to a fork, where the previous `push` trigger never fired in this
  repository — so a dependency bump could reach `main` unscanned. Advisory checks
  run via `cargo deny check advisories` against the RustSec database.
- **Coverage is reported on every PR** (`cargo-llvm-cov`, the same engine as
  `make coverage`), uploaded as an artifact and summarized in the run. It is a
  report, not a gate: no threshold can fail a build. Note the figure understates
  reality here, since `--doctests` requires nightly and this crate pins stable —
  so the many doc tests this project mandates do not count toward it.
- **`decon_dump` example** — golden-vector dumper for the `/deconstruct`
  regeneration pack (`docs/deconstruct/`). It exercises the equity engine, the
  hand-history YAML round-trip and replay, bot profiles, and player stats, so it
  declares `required-features = ["equity", "bot-profiles", "hand-histories",
  "player-stats"]` and deliberately does not build under `--no-default-features`.

### Fixed

- **Crate-root docs claimed `Card` is represented internally as a `u8`.** It is a
  `u32`. Documentation only — no code, behavior, or wire format was affected.

## [0.3.2] - 2026-07-20

EPIC-50 Phase 3: the `Principal` identity seam. A pure, additive newtype that lets
the future `pkgate` gateway name *who* is acting without the domain kernel learning
what a token is. Authentication stays entirely at the transport edge; constructing a
`Principal` verifies nothing. No transport, crypto, or token dependency enters pkcore.

### Added

- **`casino::principal::Principal`** — a `Principal(pub Uuid)` newtype, re-exported
  from the prelude. It wraps the same `Uuid` that already identifies a `Player` and
  keys `StatsRegistry`, so it drops into the existing seating, stats, and
  hand-history machinery without a second identity space. `From` converts both ways,
  and the serde wire form is byte-identical to that of the bare `Uuid`.
- **`uuid`'s `v5` feature**, on both the default and wasm32 dependency lines.
  Nothing in pkcore calls it yet; EPIC-51 uses it to map an OIDC `issuer + sub`
  pair to a stable `Principal` deterministically, so stats accumulate across logins.
- **`casino::session::SessionView` / `SeatView`** — owned, serializable per-viewer
  table read-outs (EPIC-37 Phase 2b), re-exported from the prelude.
  `PokerSession::view(viewer: Option<Principal>)` is the single kernel point where
  hole-card redaction happens: cards survive only on the seat the viewer's
  `Principal` owns, `None` is a spectator, and no view ever carries the undealt
  deck. This is EPIC-50's fine-grained authorization gate, testable with zero
  network.
- **`serde::{Serialize, Deserialize}` on `GameType` and `GamePhase`** — needed by
  `SessionView`; also makes good on the `GameType` wire-stability promise in
  `lib.rs`.

## [0.3.1] - 2026-07-18

EPIC-26a: `StatsRegistry` becomes transportable. The registry can now cross a
process or network boundary and be rebuilt into an observationally equal value on
the other side — the mechanism a future gateway or batch analytics job needs to
move accumulated player stats without re-ingesting hands.

### Added

- **`Serialize` / `Deserialize` on `StatsRegistry`.** Only the per-player stats
  travel. The optional persistence backend (`player-stats-persistence`) is
  deliberately skipped — a live trait object has no meaningful wire form — so a
  deserialized registry arrives store-less and persistence stays an explicit
  `StatsRegistry::with_store` opt-in on the receiving side. This keeps transport
  and storage as separate decisions rather than smuggling one inside the other.
- **`StatsRegistry::insert(id, stats) -> Option<PlayerStats>`** — row-level
  reconstruction that bypasses ingestion, returning the previous stats for that
  `Uuid` if any. This is the path for rebuilding a registry from precomputed
  rows: loaded from a database, produced by a batch aggregation, or received one
  player at a time across a boundary. The `bot` module's tests moved from an
  internal `insert_for_test` helper to this public method.
- **`FromIterator<(Uuid, PlayerStats)> for StatsRegistry`** — bulk reconstruction,
  so a registry can be `collect()`ed directly from any iterator of rows.

These additions are backward compatible: no existing public item changed shape,
and ingestion behavior is unaffected.

## [0.3.0] - 2026-07-17

EPIC-36: configurable bot capabilities. Adds graded decision-capability knobs to
`BotProfile` and a seeded cash-game bench for ranking profiles by result.

### Added

- **`BotProfile.decision: DecisionConfig` — graded decision-capability knobs.** New
  `bot::decision_config` module (`DecisionConfig`, `EquityMode`, `RangeMode`,
  `PotOddsConfig`) lets a profile dial equity estimation (proxy / Monte-Carlo /
  exact), range awareness (flat / position-aware), and pot-odds discipline
  independently. Every knob defaults to the historical decider behavior.
- **`examples/bot_capability_bench.rs`** — seeded, fixed-stack cash game that ranks
  YAML-configured profiles by chips per 100 hands, plus reference
  `data/bots/strong_all_on.yaml` and `data/bots/weak_all_off.yaml` configs
  (`cargo run --example bot_capability_bench` for the built-in strong-vs-weak pair).

### Changed (breaking)

- **`BotProfile` gained the public `decision` field.** Because `BotProfile` is
  constructible with a struct literal, downstream code that builds one field-by-field
  must now supply `decision` (or spread `..Default::default()` / use `BotProfile::new`,
  which fills it with the default). **Wire format is unchanged**: the field is
  `#[serde(default, skip_serializing_if = "DecisionConfig::is_default")]`, so existing
  profile YAML round-trips identically and a default `decision` serializes to nothing.

## [0.2.1] - 2026-07-09

Dependency-hygiene patch release. No public API, behavior, or wire-format changes:
the postcard binary encoding is byte-identical (verified by the solver
`test_solver_result_binary_round_trip` / `_bytes_round_trip` / `_default_save_load_round_trip`
tests), so solver caches and hand-history YAML written under 0.2.0 still load.

### Security

- **`crossbeam-epoch` 0.9.18 → 0.9.20 (RUSTSEC-2026-0204).** Fixes an invalid pointer
  dereference in the `fmt::Pointer`/`Display` impl for `Atomic`/`Shared` when the
  underlying pointer is null/invalid. Pulled in transitively via `rayon`; the bump is
  a lockfile-only change.

### Changed

- **`postcard` no longer drags in `heapless` / `atomic-polyfill`.** The dependency now
  sets `default-features = false` (keeping only `alloc` + `use-std`), dropping
  postcard's default `heapless-cas` feature. This removes the unmaintained
  `atomic-polyfill` crate (**RUSTSEC-2023-0089**) from the dependency tree of *every*
  pkcore consumer. pkcore only calls `to_allocvec`/`from_bytes`, neither of which needs
  `heapless`, so the binary format is unchanged. Downstream crates that added a
  `RUSTSEC-2023-0089` ignore to their `deny.toml` can drop it once they upgrade to
  0.2.1.

### Removed

- The `RUSTSEC-2023-0089` entry from pkcore's own `deny.toml` ignore list — no longer
  needed now that `atomic-polyfill` is absent from the tree.

## [0.2.0] - 2026-07-07

This release closes the P0–P8 items of the Fable 5 audit
(`docs/AUDIT_Fable_5.md`): 

- confirmed variant-engine rule bugs (Part II)
- published-crate panic boundary (P1)
- first kernel-purity step (P2)
- format-crate error de-leak (P3)
- long-standing `todo!()`/operator cleanup with a lint gate (P4)
- trainer determinism plus stats-store durability (P5)
- semver posture for 0.2.0 (P6)
- CI coverage gaps (P7)
- engine transition surface (P8)
- major bump to 0.2.0 reflects the accumulated breaking changes:
  - P3 error-type de-leak
  - `#[non_exhaustive]` additions
  - The breaking half of P2
    - flipping the default feature set to drop `store`/`terminal`
    - remains deferred to a later release.

### Changed

#### `casino` table module rename

The two poker-engine implementations were renamed so the primary,
`&mut self`-based engine is now the default `Table`:

- Module `casino::table` (the interior-mutability engine) → `casino::table_celled`.
- Module `casino::table_no_cell` (the `&mut self` engine) → `casino::table`.
- Type `TableNoCell` → `Table` (now `casino::table::Table`).
- Type `Seats` → `SeatsCell` (now `casino::table_celled::seats::SeatsCell`).
- `TableCelled`, `PlayerNoCell`, `SeatNoCell`, and `SeatsNoCell` keep their
  names but move with their modules; the prelude re-exports were updated to match.

Breaking for downstream code importing `TableNoCell`, `casino::table::TableCelled`,
or `Seats` — folded into the 0.2.0 major bump.

#### `casino` package reorganization (follow-up to the table rename)

The rename's leftovers were cleaned up and the module tree reorganized
(`docs/superpowers/specs/2026-07-06-casino-reorg-design.md`):

- **`NoCell` suffixes dropped.** `PlayerNoCell` → `casino::table::Player`,
  `SeatNoCell` → `casino::table::Seat`, `SeatsNoCell` → `casino::table::Seats`.
  The interior-mutability twins keep their names (`casino::player::Player`,
  `casino::table_celled::seats::seat::Seat`).
- **Prelude flat names now mean the primary engine.** `prelude::Player` and
  `prelude::Seat` refer to the `casino::table` types; the celled `Player` and
  `Seat` lost their flat prelude exports and are reachable via module paths.
  Non-colliding celled types (`TableCelled`, `SeatCell`, `SeatsCell`,
  `TableLog`, `GameState`, …) keep their flat exports.
- **Shared vocabulary types moved out of `table_celled`** to casino-level
  modules, so neither engine imports from the other:
  `casino::position` (`Position`, `Positions`), `casino::winnings`
  (`Winnings`, `PotWin`), `casino::equity` (`Seatbit`, `SeatEquity`,
  `TableEquity`), and `TableAction` joined `PlayerAction` in
  `casino::action`. `TableLog` stays in `casino::table_celled::event`.
- **`casino/table.rs` split** (was 5,800 lines) into `table/player.rs`,
  `table/seat.rs`, `table/seats.rs`, `table/actions.rs` (betting actions),
  and `table/transition.rs` (`legal_actions`/`apply_action`); public paths
  are unchanged.

Breaking for downstream code importing the `*NoCell` names, the old
`table_celled` paths of the moved vocabulary types, or relying on
`prelude::Player`/`prelude::Seat` meaning the celled types — folded into the
0.2.0 major bump.

### Fixed

#### PLO pot-limit betting (audit II.1 / II.2)

`act_raise()` now sizes the max raise off `effective_pot()` (pot + all live wagers) instead of `self.pot`, so
  the standard pot-open — e.g. to 350 in a 50/100 game — is legal again rather
  than rejected as `ExceedsBettingCap`. Over-pot all-ins now clamp to the pot
  (routed through `act_raise`) instead of bypassing the cap entirely.
- **Razz bring-in treated the ace as high (audit II.4).**
  `third_street_extreme_upcard_seat` now ranks the ace low (new
  `California::ace_low_rank()`), so a King correctly brings in over an Ace.
- **Stud/Razz action order followed the button, not the upcards (audit II.5).**
  `next_to_act` now seeds from `first_to_act_this_street`, so Stud/Razz action
  follows the upcards (bring-in-relative on 3rd street, best-visible thereafter).
  NLHE is provably unchanged (that resolver still returns UTG for Hold'em).
- **Fixed-limit completion / stud betting ladder (audit II.3)** and **stud antes
  are now dead money (audit II.6)** rather than being credited toward the
  bring-in seat's call.
- Regression tests added for each of the above (`plo_pot_open`,
  `plo_over_pot_all_in_clamps_to_pot`, `razz_bring_in_is_highest_ace_low`, …),
  and a CI gate now runs the variant replay-consistency round-trips (FLHE / PLO /
  stud / razz) that were previously `#[ignore]`d.
- **`ExploitTrainer` was irreproducible despite a fixed seed (audit II.9).**
  `TrainingConfig` gained a `seed: u64` field (default `42`) that now seeds both
  the Gaussian mutation stream *and* every fitness session:
  `evaluator::evaluate` takes a seed and threads a deterministic
  per-`(opponent, replicate)` seed into `SimTable::with_seed`. The derivation is
  independent of the candidate, so every candidate is scored on identical hands
  (common random numbers). Two `train()` calls with the same config now produce
  a byte-identical `best_config`.
- **`ExploitTrainer`'s convergence early-exit could never fire (audit II.8).**
  The check is now `sigma <= sigma_tol` (was `<`); since `sigma` clamps *at*
  `sigma_tol`, the strict comparison meant a converged run burned every
  generation (~3M simulated hands at the defaults).
- **A single truncated file bricked the whole player-stats directory (audit
  II.10).** `YamlPlayerStatsStore::save` is now atomic (temp-file +
  `fs::rename`), and `load_all` skips-and-logs an unreadable/malformed file
  (via `log::warn!`) instead of failing every player's load on the first bad
  file.
- **Examples missing `required-features` broke `cargo test
  --no-default-features` (audit II.11 / P7).** Not just the `calc` example the
  audit named — seven examples (`calc`, `audit`, `export_hups_bin`,
  `generate_bcm`, `hup_dump`, `insert_distinct`, `preflop`, `pluripop`) used
  `equity`/`store`/`terminal` APIs with no `[[example]]` entry, so they were
  built unconditionally and failed to compile without those features. Each now
  declares its `required-features`. The full `cargo test --no-default-features`
  suite (9,634 tests) is green.
- An unconditional `use crate::PKError` in `util/terminal.rs` warned on wasm
  (it is only used by non-wasm functions); now gated to match, so the wasm
  build is warning-clean.

### Added

- **`PKError::BcmUnavailable` + a non-panicking BCM loader (audit P1).** The
  binary-card-map statics no longer `unwrap()` on a missing `bcm.zst`: a new pure
  `load_bc_rank_map(path) -> Result<…, PKError>` and blessed `bc_rank_hashmap()`
  accessor return `Err(PKError::BcmUnavailable)` instead of aborting. This fixes
  the hard panic that hit every crates.io consumer of `SortedHeadsUp::wins()` and
  the `StartingHands` BCM case-evals.
- `keywords`, `categories`, and `[package.metadata.docs.rs] all-features = true`
  to the manifest, so docs.rs renders the feature-gated items with their
  "available on feature X" banners.
- **The six `Cards` bit-operators are implemented (audit P4 / Part I #1)** — the
  unanimous P0 of all three prior audits. Because `Cards` is an
  `IndexSet<Card>`, `&`/`|`/`^` (and their `*Assign` forms) are the set
  operations `Bard`'s bitmask operators correspond to: intersection, union, and
  symmetric difference. Doc examples + colocated unit tests included.
- **`PKError::NotImplemented`** — a recoverable "recognised but unfinished"
  error. `TableCelled::act_pay_out` and `SortedHeadsUp::hup_result_from_shift`
  now return it instead of panicking through `todo!()`, fixing the
  doc-contradicts-body defect where `act_pay_out`'s `# Errors` named a variant
  that did not exist (audit Part I #4).
- Two new cargo features that make the kernel's storage and terminal layers
  optional (audit P2 / III.6.1):
  - `store` — the SQLite-backed HUP store (`Sqlable`, `Connect`, `HUPResult`'s
    DB methods) and the zstd-compressed binary card map (`FiveBCM`,
    `SevenFiveBCM`, `bc_rank_hashmap`, `SortedHeadsUp::wins`). Pulls in
    `rusqlite` (bundled SQLite) and `zstd`.
  - `terminal` — `Terminal::pause` (raw-mode key reads) and ANSI colour output
    in `casino::table` / `analysis::nubibus`. Pulls in `termion`.
  Both are **on by default**, so a plain `cargo add pkcore` and every existing
  consumer are unaffected — the compiled API is identical. Building with
  `default-features = false` now produces a storage-free, headless (pure) build;
  opt back in with `features = ["store", "terminal"]`.

### Changed

- `rusqlite`, `zstd`, and `termion` are now optional dependencies, gated behind
  `store`/`terminal`. With default features off they no longer appear in the
  dependency tree — enforced by a new CI purity gate and `make check-purity`.
  (`serde_yaml_bw` still arrives transitively via `pkstate`; that is the
  documented upstream ceiling, `AUDIT_Fable_5.md` III.1.)
- The `UNIQUE_HANDS` five-card distinct-hands enumeration (which silently
  degraded to empty when its generated input file was absent) now lives behind a
  new non-default `generators` feature, keeping the self-generated-data path out
  of the default published API.
- Packaging hygiene (audit P1): fixed the `CLAUDE.md` exclude casing so internal
  docs no longer ship, and excluded `DIARY.md`, `marathon_failure.yaml`, and
  `generated/kuhn-repl-history` from the published crate.
- **Public error surfaces no longer leak format-crate types (audit P3 /
  III.6.2).** Following the `PokerBenchError` template, the serialization crates'
  error types are stringified onto owned errors:
  - `HandHistory`/`HandCollection::{from,to}_yaml` now return a new owned
    `HandHistoryError` instead of `serde_yaml_bw::Error`.
  - `BotError::Yaml` and `SolverError::{Json, Binary}` now carry `String`
    instead of `serde_yaml_bw::Error` / `serde_json::Error` / `postcard::Error`.
    (`SolverError::Io(std::io::Error)` is unchanged — std is not a leak.)
  The `From` impls remain the conversion seams, and a new `clippy.toml`
  `disallowed-types` gate keeps these format-crate error types out of public
  signatures going forward. `Sqlable`'s `rusqlite` surface is covered by the
  `store` feature gate from this same release. This is *source-breaking only*
  for callers that named one of those format-crate error types directly; callers
  using `?`/`unwrap` are unaffected.

- **No unfinished `todo!()` may ship (audit P4).** Every reachable `todo!()` in
  `src/` was eliminated: `Cards::clean` is now implemented (element-wise
  `Card::clean`); the structurally-undefined `Pile` stubs
  (`card_at`/`clean`/`swap`/`the_nuts`/`add` on fixed-size hands) and the
  deliberately-deferred methods became messaged `unimplemented!("…")` that
  explain the absence and point at the `.cards()` workaround. A new
  `clippy.toml` `disallowed-macros = [std::todo]` gate — enforced by CI's
  existing `-Dclippy::all` / `-D warnings` — keeps `todo!()` out of lib/bin code
  going forward, the same mechanism the `unwrap` cleanup used.
  (`unimplemented!` is intentionally not gated: it is the sanctioned marker for
  an operation undefined-for-a-type, which is why the `Pile` over-specification
  can stay deferred.)

- **Engine transition surface (audit P8).** `TableNoCell` now exposes the
  Kuhn-shaped pair `legal_actions(seat) -> Vec<PlayerAction>` (advisory,
  non-mutating — reports the legal fold/check/call/bet/raise/all-in with
  `Bet`/`Raise` at minimum legal size) and `apply_action(seat, action)` (a single
  dispatch point to the `act_*` methods). `legal_actions`' raise checks mirror
  `act_raise` exactly, so it never reports an action the engine would then
  reject — a fidelity invariant covered by table-driven tests. This is the
  WIT-mappable boundary the kernel program targets, and it lets betting-rule
  correctness be asserted directly rather than probed. The surface is
  **feature-free**: `casino::action::PlayerAction` is now the single canonical
  action enum — un-gated, `Display`-able, and re-exported from
  `bot::player_action` (unifying the two formerly-identical enums and collapsing
  the `BotProfile::decide` bridge to an identity) — so `legal_actions` /
  `apply_action` compile and are tested with `--no-default-features`. Stud/razz
  voluntary betting (bring-in completion via `Raise(small_bet)`) is covered and
  tested; the bring-in itself stays a forced post (`act_bring_in`), like blinds.
  `SimTable`'s action dispatch was rewritten to reconcile the decider's choice
  against `legal_actions` and route through the engine's `apply_action` — the
  old "try an `act_*` and fall back on rejection" pattern (III.5) is gone, and
  the 1000-hand chip-conservation marathon still passes.
- **Semver posture hardened for 0.2.0 (audit P6).**
  - `PKError`, `TableAction`, `ActionType`, and `GameType` are now
    `#[non_exhaustive]`. Downstream `match`es on them must add a wildcard arm,
    but adding a variant is henceforth a non-breaking (minor) change — important
    for the two serialized wire enums (`TableAction`, `ActionType`) and for the
    growing `PKError`/`GameType`.
  - `From<std::io::Error> for PKError` now maps to `InvalidIO` instead of
    `DBConnectionError`, so a filesystem error no longer masquerades as a
    database outage (the `rusqlite` seam keeps `DBConnectionError`).
  - Re-enabled `cargo-semver-checks` in CI as a dedicated `Semver` job — the
    mechanism that forces future breaking changes to take a deliberate version
    bump.
  - Documented the **card `Display` ↔ `FromStr` wire-format stability promise**
    (crate-root docs): `"6♠ 6♥"`-style encodings and the wire-enum `serde`
    representations are a public contract that `pkpy` and hand-history YAML rely
    on.

### Removed

- The `dotenvy` dependency. `HUPResult::db_path` now reads `HUPS_DB_PATH` via
  `std::env::var` directly (no `.env` file auto-loading).

### Compatibility

0.2.0 is a **deliberate breaking release** (hence the minor bump in 0.x). The
break is narrow, and assessed against every in-tree dependant (`pkarena0-web`,
the `pkdealer` crates, `pkgto-web`, `pkkuhn-web`, `pkpy`, `exgto`):

- **The one broad break: the `#[non_exhaustive]` enums (P6).** Any downstream
  `match` on `PKError`, `TableAction`, `ActionType`, or `GameType` without a
  wildcard arm will no longer compile and must add `_ => …`. This is the intended
  protective change; the fix is mechanical. (One in-repo example, `replay_play`,
  needed exactly this arm.)
- The feature work (P2) is safe: consumers all take the default feature set,
  which still includes `store` + `terminal` — nothing they compile changed.
- The error-surface work (P3) is *source-breaking in principle* only for a
  caller that named a format-crate error type (`serde_yaml_bw::Error`, etc.) in a
  `match` arm or a typed `From`/`?` seam. None do — the consumers that call
  `from_yaml`/`to_yaml` propagate through `Box<dyn Error>`, `match`, or
  `Display`, all agnostic to the concrete error type.
- The P4 work is additive (new `Cards` operators, a new `PKError` variant, and
  `todo!()`→`unimplemented!()`/`Err` swaps behind previously-panicking methods).
- `From<io::Error>`'s new `InvalidIO` target (P6) changes which `PKError` a
  filesystem failure produces; only a consumer asserting the exact old
  `DBConnectionError` value would notice, and none do.
- **Replay compatibility (variants).** The 0.1.9 variant rule fixes — the Razz
  ace-low bring-in seat, fixed-limit stud raise exactness, and dead antes —
  change replay semantics, so a stud/razz/FLHE/PLO hand history recorded under an
  earlier 0.1.x may not replay identically (or at all) under 0.2.0. The
  `Display` ↔ `FromStr` card wire-format promise is unchanged; this is about
  *engine* replay, not the card encoding. No committed fixtures break — the only
  replayed archive is NLHE, which is unaffected.

Still deferred to a **later** release (not in 0.2.0): flipping `default` to drop
`store`/`terminal` (P2), and deprecating `TableCelled` + pruning
`CardsCell`/`SeatCell`/`TableLog`/`TableCelled` from the prelude (P4). See the P2
and P4 status notes in `docs/AUDIT_Fable_5.md`.

## [0.1.8] - 2026-06-20

### Added

- `Game::street_equities()` and `StreetEquity` (behind the `equity` feature):
  a unified per-seat odds normalizer that dispatches across `DealEval`,
  `FlopEval`, `TurnEval`, and `RiverEval`, returning split-pot equity
  (`win + tie/2`) as fractions for every street.

## [0.1.7] - 2026-06-20

### Added

- `AgentFidelity.prompt: Option<String>` — the reconstructed prompt text sent to
  the model, captured by arena recorders so offline cost analysis can re-tokenize
  it against a target model's tokenizer (pkdealer EPIC-44 Phase 3). Optional and
  serde-skipped when absent, so existing hand histories are unaffected.

## [0.1.6] - 2026-06-19

### Added

- `pokerbench` module (behind a new `pokerbench` cargo feature, off by default):
  a [PokerBench](https://github.com/pokerllm/pokerbench) (HuggingFace
  `RZ412/PokerBench`) scenario model and scoring for benchmarking LLM poker
  agents against solver-optimal labels (EPIC-43 Phase 1).
  - `PokerBenchScenario`, `PokerBenchAction`, `PokerBenchSplit`: a parsed 6-max
    No-Limit Hold'em decision point plus the solver-optimal action.
  - `PokerBenchScenario::load_csv` / `load_json`: loaders for the dataset's
    structured CSV columns and natural-language JSON `instruction` forms.
  - `PokerBenchScenario::canonical_seating`: resolves PokerBench position labels
    to 0-based seats (button at seat 0) with the hero seat identified, so a
    downstream seat-indexed state maps directly.
  - `score_action` / `ActionScore`: action-accuracy and pot-normalized size
    error against the optimal label (`ev_loss` reserved for a later equity pass).
  - `PB_BIG_BLIND` / `PB_EFFECTIVE_STACK`: documented conventions for fields the
    dataset does not carry (stacks, big blind).

  Analysis-only and additive: pulls in no new dependencies, changes no existing
  type, and the default build is unaffected.

## [0.1.3] - 2026-05-31

### Added

- `hand_history::AgentFidelity`: per-action provenance describing what an agent
  *produced* versus what the table *applied* — raw response text, a
  `was_coerced` flag, the originally intended action/amount, LLM token counts,
  and the model id. Analysis-only and ignored by `HandHistory::replay`.
- `hand_history::Action::agent`: optional `AgentFidelity` field. Skipped during
  serialization when absent, so existing YAML/JSON hand histories round-trip
  unchanged and legacy files deserialize with `agent: None`.
- `HandHistory::attach_agent_fidelity`: attaches agent metadata to a hand's
  voluntary (non-`Post`) actions in canonical order via a seat-checked
  positional zip; mismatched entries are skipped rather than misattributed.
- `HandHistory::voluntary_actions_mut`: low-level accessor returning mutable
  references to every voluntary action across all streets, for bespoke matching.

These additions are backward compatible: no existing public item changed shape
on the wire, and `replay` behavior is unaffected by the new metadata. Driven by
`ImperialBower/pkdealer` EPIC-40 Phase 4 (arena recorder agent-fidelity
annotations).

[0.7.0]: https://github.com/ImperialBower/pkcore/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/ImperialBower/pkcore/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/ImperialBower/pkcore/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ImperialBower/pkcore/compare/v0.3.5...v0.4.0
[0.3.5]: https://github.com/ImperialBower/pkcore/compare/v0.3.4...v0.3.5
[0.3.4]: https://github.com/ImperialBower/pkcore/compare/v0.3.3...v0.3.4
[0.3.3]: https://github.com/ImperialBower/pkcore/compare/v0.3.2...v0.3.3
[0.3.2]: https://github.com/ImperialBower/pkcore/compare/v0.3.1...v0.3.2
[0.3.1]: https://github.com/ImperialBower/pkcore/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/ImperialBower/pkcore/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/ImperialBower/pkcore/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/ImperialBower/pkcore/compare/v0.1.8...v0.2.0
[0.1.3]: https://github.com/ImperialBower/pkcore/releases/tag/v0.1.3
