# EPIC-140 results: what each rule does to a small game

These are the results of Phase 4 of
[EPIC-140](epics/EPIC-140_The_Solvability_Ladder.md).

| | |
|---|---|
| Date | 2027-01-01 |
| pkcore | `0.31.0`, branch `EPIC-140`, on top of `fb658794` |
| Solver | alternating DCFR, `1.5 / 0 / 2` |
| Target | exploitability 0.0001 antes a hand, looked at every 5 iterations |
| State limit | 2,000,000 |
| Command | `cargo run --release --features full --example variant_ladder` |

Two runs print the same bytes. No rung went over budget. The biggest has 6,076
states.

- **States visited** is the cost to solve. It does not depend on the machine.
- **Edge** is what the solved strategy wins, in antes a hand. `uniform` picks at
  random. `early` is the same solver after 25 iterations.
- **Hands** is how many hands until that edge is clear of luck at 95%.
- **Mixed** is the share of information sets where the solved strategy mixes.

## The table

### Ranks, from Kuhn

| Rules | Info sets | States | Iterations | States visited | Edge, uniform | Hands, uniform | Edge, early | Hands, early | Mixed | Class | Target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ranks 3, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 12 | 55 | 1370 | 150700 | 0.1426 | 254 | 0.0004 | 35275174 | 42% | C5-H7 | reached |
| ranks 4, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 16 | 109 | 435 | 94830 | 0.1416 | 272 | 0.0006 | 15098339 | 44% | C4-H7 | reached |
| ranks 5, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 20 | 181 | 435 | 157470 | 0.1502 | 250 | 0.0004 | 27607971 | 40% | C5-H7 | reached |
| ranks 6, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 24 | 271 | 255 | 138210 | 0.1502 | 255 | 0.0008 | 8838607 | 42% | C5-H6 | reached |
| ranks 8, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 32 | 505 | 390 | 393900 | 0.1690 | 204 | 0.0013 | 3275027 | 38% | C5-H6 | reached |
| ranks 13, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 52 | 1405 | 80 | 224800 | 0.1812 | 182 | 0.0005 | 29468129 | 33% | C5-H7 | reached |

### Copies of each rank, from Leduc

| Rules | Info sets | States | Iterations | States visited | Edge, uniform | Hands, uniform | Edge, early | Hands, early | Mixed | Class | Target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 1936 | 1295 | 5014240 | 0.7133 | 103 | 0.0264 | 49595 | 35% | C6-H4 | reached |
| ranks 3, copies 3, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 2161 | 1270 | 5488940 | 0.8137 | 87 | 0.0297 | 51267 | 33% | C6-H4 | reached |
| ranks 3, copies 4, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 2161 | 1260 | 5445720 | 0.8462 | 81 | 0.0381 | 33482 | 31% | C6-H4 | reached |

### Board card, from Kuhn and from Leduc

| Rules | Info sets | States | Iterations | States visited | Edge, uniform | Hands, uniform | Edge, early | Hands, early | Mixed | Class | Target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ranks 3, copies 1, board 0, ante 1, bets 1 and 1, cap 1 | 12 | 55 | 1370 | 150700 | 0.1426 | 254 | 0.0004 | 35275174 | 42% | C5-H7 | reached |
| ranks 3, copies 1, board 1, ante 1, bets 1 and 1, cap 1 | 84 | 217 | 800 | 347200 | 0.3497 | 60 | 0.0018 | 1515538 | 39% | C5-H6 | reached |
| ranks 3, copies 2, board 0, ante 1, bets 2 and 4, cap 2 | 18 | 136 | 135 | 36720 | 0.3494 | 86 | 0.0014 | 2111470 | 28% | C4-H6 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 1936 | 1295 | 5014240 | 0.7133 | 103 | 0.0264 | 49595 | 35% | C6-H4 | reached |

### Bets and raises a round, from Leduc

| Rules | Info sets | States | Iterations | States visited | Edge, uniform | Hands, uniform | Edge, early | Hands, early | Mixed | Class | Target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 1 | 120 | 730 | 935 | 1365100 | 0.6503 | 74 | 0.0051 | 1228158 | 32% | C6-H6 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 1936 | 1295 | 5014240 | 0.7133 | 103 | 0.0264 | 49595 | 35% | C6-H4 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 3 | 528 | 3718 | 1605 | 11934780 | 0.7999 | 99 | 0.0391 | 20776 | 37% | C7-H4 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 4 | 840 | 6076 | 1550 | 18835600 | 0.8940 | 87 | 0.0440 | 17071 | 41% | C7-H4 | reached |

### Bet sizes, from Leduc

| Rules | Info sets | States | Iterations | States visited | Edge, uniform | Hands, uniform | Edge, early | Hands, early | Mixed | Class | Target |
|---|---|---|---|---|---|---|---|---|---|---|---|
| ranks 3, copies 2, board 1, ante 1, bets 1 and 2, cap 2 | 288 | 1936 | 1195 | 4627040 | 0.4436 | 104 | 0.0186 | 49187 | 33% | C6-H4 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 2 and 4, cap 2 | 288 | 1936 | 1295 | 5014240 | 0.7133 | 103 | 0.0264 | 49595 | 35% | C6-H4 | reached |
| ranks 3, copies 2, board 1, ante 1, bets 4 and 8, cap 2 | 288 | 1936 | 1365 | 5285280 | 1.3335 | 67 | 0.0360 | 34662 | 34% | C6-H4 | reached |

## What each dial did

| Dial up | Cost to solve | Hands against `uniform` | Hands against `early` | Mixed |
|---|---|---|---|---|
| Ranks, 3 to 13 | No clear trend: 95 thousand to 394 thousand | Down a little, 254 to 182 | No clear trend: 3 million to 35 million | Down, 42% to 33% |
| Copies, 2 to 4 | Flat, 5.0 to 5.5 million | Down a little, 103 to 81 | Down, 50 to 33 thousand | Down a little, 35% to 31% |
| Board card, Kuhn | Up 2.3 times | Down, 254 to 60 | Down, 35 to 1.5 million | Flat |
| Board card, Leduc | Up 137 times | Up a little, 86 to 103 | Down, 2.1 million to 50 thousand | Up, 28% to 35% |
| Cap, 1 to 4 | Up 14 times | No clear trend, 74 to 103 | Down, 1.2 million to 17 thousand | Up, 32% to 41% |
| Bets, 1 and 2 to 4 and 8 | Up a little, 4.6 to 5.3 million | Down, 104 to 67 | Flat, then down, 49 to 35 thousand | Flat |

In plain words:

- **The board card and the raise cap make a game costly.** More cards do not.
  Thirteen ranks is 26 times the states of three ranks, and only 1.5 times the
  cost: each of its iterations does more good.
- **A random player is found out at once, in every game.** The range is 60 to 272
  hands. This column hardly tells the games apart, so the class label does not use
  it.
- **The `early` column does tell them apart**, from 17 thousand hands to 35
  million.
- **On the cap and the board card, cost and shelter pull against each other.** The
  costlier the game, the sooner the solver's edge shows against `early`.

## How far to trust it

- **`early` is not the same player in each game.** It always studies for 25
  iterations. In a bigger game that is less study. So part of the fall in the
  `early` column comes from a weaker opponent, not from the rules.
- **The cost of a small game is jumpy.** Exploitability does not fall in a
  straight line, so a run can pass the target early by luck. At a target of 0.001
  the cost of the ranks rungs is in another order. The order of the cap rungs is
  the same.
- **A loose target breaks the `early` column.** At 0.01, every rung with no
  board card stops at or before 25 iterations. The solver is then no better
  than `early`, and the cell says `never`.
- **Mixed counts sets that the strategy never reaches.** A person does not have to
  learn those.
- **These are small games.** Nothing here says how hold'em, Omaha or stud behave.

## The bands

The `H` part of the label is the hands against `early`. The labels fall into three
groups. The names say what a game is like, not how good it is. They are only in
this document; the code does not use them.

| Band | Labels | Games |
|---|---|---|
| Cheap and hidden | `C4` or `C5`, `H6` or `H7` | Every game with no board card, and Kuhn with one |
| Costly and hidden | `C6-H6` | Leduc with one bet a round |
| Costly and exposed | `C6` or `C7`, `H4` | Every other Leduc game |

No game here is `H5`, so the line between hidden and exposed is not exact.

## No "optimal" yet

Decided 2027-01-01: this document does not say which band is best. Only one game is
both costly and hidden, and one game is not enough for a rule. Also, `early` is a
weaker player in a bigger game, so part of the fall in `H` may not come from the
rules. Look again when there are bigger games on the ladder.
