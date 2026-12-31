# EPIC-129: results

pkcore's river solver against `noambrown/poker_solver`. The plan is
[EPIC-129](epics/EPIC-129_The_River_Oracle.md).

## The oracle on this machine

Measured 2026-12-24. Commit `6a10442`, Apple clang 21.0.0, cmake 4.5.2.

`make oracle-build` does this:

```sh
cmake -S ../../noambrown/poker_solver/cpp -B target/oracle -DCFR_USE_DOUBLE=ON -DCMAKE_BUILD_TYPE=Release
cmake --build target/oracle
```

What its files mean, checked by running it:

| Question | Answer |
|---|---|
| Does a bet count toward `max_raises`? | Yes. `1` gives no raises. `2` gives one raise after a bet. `0` acts like `1`. |
| Is `stack` the chips behind? | Yes. Pot 1000 and stack 700 caps the bet at 700. |
| Does it read the six per-situation size lists? | No. The tree does not change. |
| How big is a raise? | The size times the pot after the call, on top of the call. Pot 1000, bet 500, size 0.5: the raise is 1000, named `r1000`. It is capped at the chips left, and there is no minimum raise. |
| In what order are the actions? | `c` before `f`. pkcore's tree has fold first, so pkcore matches them by name. |
| What does it do to the weights? | It scales them to add up to 1, and leaves out hands of weight 0. |
| Does it print the value of the game? | No. pkcore computes that value from the oracle's strategy. |

## The seven spots

pkcore stops at 0.5% of the pot, the oracle at 0.1%. All numbers are chips a
hand. Run `make oracle-river` for a live table, or
`cargo test --features full --test oracle_river` for the recorded check.

| Spot | Pot | Oracle's strategy, scored by the oracle | The same, scored by pkcore | pkcore's own strategy | Value, oracle | Value, pkcore |
|---|---|---|---|---|---|---|
| Dry board, 12 hands | 1000 | 0.349660 | 0.349660 | 4.915673 | 40.339 | 39.876 |
| Polarised river | 200 | 0.193925 | 0.193925 | 0.681828 | 49.999 | 49.991 |
| Wet board, 40 hands | 1000 | 0.340100 | 0.340100 | 4.714264 | 31.446 | 31.490 |
| The same, with weights | 1000 | 0.468825 | 0.468825 | 4.782695 | -6.926 | -6.830 |
| The same, with all-in | 1000 | 0.391464 | 0.391464 | 4.780313 | -6.940 | -7.576 |
| Wet board, 20 hands, one raise | 1000 | 0.470931 | 0.470931 | 4.939033 | -40.638 | -41.603 |
| Wet board, 10 hands, three raises | 1000 | 0.648735 | 0.648735 | 4.942980 | 64.300 | 63.885 |

- **The two best responses agree** to all six decimals that the oracle prints.
  The tolerance was `1e-6` of the pot.
- **The two game values agree** within 0.1% of the pot. The limit was 0.5%.
- **The strategies do not agree**, by up to 0.97 for one probability. That is
  not a fault. A spot can have many good strategies, and pkcore stops earlier.
- No disagreement is left to explain.

## Speed

Measured 2026-12-29 on an Apple M1, with `make oracle-river`. Both solvers go to
0.5% of the pot.

| Spot | Seconds, pkcore | Seconds, oracle | pkcore / oracle |
|---|---|---|---|
| Dry board, 12 hands | 0.035904 | 0.000035 | about 1,000 |
| Polarised river | 0.003649 | 0.000056 | about 65 |
| Wet board, 40 hands | 0.328479 | 0.000258 | about 1,300 |
| The same, with weights | 0.163500 | 0.000258 | about 630 |
| The same, with all-in | 0.586624 | 0.000363 | about 1,600 |
| Wet board, 20 hands, one raise | 2.297966 | 0.000875 | about 2,600 |
| Wet board, 10 hands, three raises | 0.388449 | 0.000442 | about 880 |

How to read them:

- **Only iterations are counted.** Set-up, reading files and exploitability
  checks are not, for both solvers.
- **pkcore's time is measured directly.** A new solver does as many iterations
  as the solve needed.
- **The oracle's time is calculated.** It prints whole milliseconds, and it
  needs less than one. So the table takes its mean time for one iteration, from
  a run of 100,000, times the iterations it needed.
- **The two do not check equally often.** pkcore checks every 25 iterations. The
  oracle checks at 5, 10, 20, 40 and so on. Each can do more iterations than it
  needs.
- **pkcore walks the tree once for each pair of hands.** The oracle walks it once
  for a whole range. [EPIC-131](epics/EPIC-131_Vectorised_Engine.md) plans that
  for `pksolver`.
