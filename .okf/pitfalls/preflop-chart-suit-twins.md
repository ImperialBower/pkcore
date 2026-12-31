---
type: Pitfall
title: Preflop chart and suit twins
description: Find the same matchup in other suits by changing the suits of the cards, never by a label; and check the whole preflop chart each time it changes.
tags: [equity, preflop, hup, suit-shift, generated-data]
timestamp: '2026-12-31T00:00:00Z'
---

# Invariant

* Two matchups are suit twins only if a change of suits turns one into the
  other. `Shifty::shifts` tries all 24 orders of the suits. There are 47,008
  different matchups in the 812,175 rows of the chart.
* The odds belong to the hand. If a change of suits makes the other hand the
  higher one, wins and losses change places.
* Fixed code does not fix saved data. If the code that makes a data file
  changes, make the file again.

# How it was broken

From 2023 to `0.28.0`, twins were found with a label, `SuitTexture`. The label
depends on which hand is higher, so A♠ 9♠ - A♥ 5♠ got the odds of
A♠ 5♠ - A♥ 9♠. The odds were copied from twin to twin, and 39,395 rows of the
chart were wrong. Two earlier faults were fixed in the code in 2023, but their
wrong rows stayed: they are 62% of the total. Fixed in `0.28.1`.

# What guards it now

* `make audit-hups` counts every matchup again with no pkcore code.
* The test `chart_is_the_audited_one` fails if `generated/hups.bin` changes. The
  audit prints the new checksum for the test only if the chart is right.
* `distinct_from_csv_has_every_matchup_once` checks the list of 47,008 matchups.

The steps are in [HUP equity databases](/data/hup-databases.md).

# Tell-tale symptom

A better hand of the same type loses in the chart: A♠ 9♠ had 28.3% against
A♥ 5♠, not 61.0%.

# Citations

[1] [DEFECT_072_preflop_chart_wrong_rows](https://github.com/ImperialBower/pkcore/blob/main/docs/defects/DEFECT_072_preflop_chart_wrong_rows.md)
[2] [RCA_072_preflop_chart_wrong_rows](https://github.com/ImperialBower/pkcore/blob/main/docs/defects/RCA_072_preflop_chart_wrong_rows.md)
