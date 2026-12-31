# Recorded river spots

Seven river spots, and the answers of another solver. `tests/oracle_river.rs`
reads them. The other solver is not needed to run that test.

| File | What it is |
|---|---|
| `*.subgame.json` | the spot, written for pkcore |
| `*.dump.json` | the strategy that `noambrown/poker_solver` found |
| `*.oracle.json` | the exploitability it printed for that strategy, in chips a hand |

Spots 1 to 5 recorded on 2026-12-24, and spots 6 and 7 on 2026-12-29, with <https://github.com/noambrown/poker_solver> at
commit `6a10442`, built with double precision, for each spot:

```sh
river_solver_optimized --config <spot>.subgame.json --algo dcfr \
  --iters 20000 --target-exp <pot / 1000> --dump-strategy <spot>.dump.json
```

`make oracle-record` runs this for all seven and writes new recordings.

The hands of spots 3 to 5 are a random sample (40 hands for each player, cards
of rank five and higher). The weights of 4 and 5 are random, from 0.1 to 1.

Spot 6 is every second hand of spot 4, with all-in and `"max_raises": 2`: one
bet and one raise.

Spot 7 is every second hand of spot 6, with stack 9500, one bet size and
`"max_raises": 4`: one bet and three raises.

The program prints six decimals and writes ten digits for a probability.
