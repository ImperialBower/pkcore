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
| In what order are the actions? | `c` before `f`. pkcore's tree has fold first, so pkcore matches them by name. |
| What does it do to the weights? | It scales them to add up to 1, and leaves out hands of weight 0. |
| Does it print the value of the game? | No. pkcore computes that value from the oracle's strategy. |

## The five spots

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

- **The two best responses agree** to all six decimals that the oracle prints.
  The tolerance was `1e-6` of the pot.
- **The two game values agree** within 0.07% of the pot. The limit was 0.5%.
- **The strategies do not agree**, by up to 0.97 for one probability. That is
  not a fault. A spot can have many good strategies, and pkcore stops earlier.
- No disagreement is left to explain.
