# Defect: `Dealer` deals in a player with no chips

**File:** `docs/defects/DEFECT_061_dealer_deals_in_a_broke_player.md`  
**Date:** 2026-12-26  
**Severity:** Medium — wrong blinds or a hand that will not start; `PokerSession` and `SimTable` users are not affected if they call `eliminate_busted`  
**Status:** Fixed in `0.26.2`  
**Introduced in:** `a59522d1` (2026-03-02)  
**Fixed in:** `0.26.2` (not yet committed)  
**Found by:** the automated review in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md); proved by a failing test on 2026-12-26

---

## Summary

A player with no chips stayed in the next hand that `Dealer::start_hand` began.
They got cards and could owe a blind. If they owed one, the start failed after
the button had moved, and any blind already posted stayed on the table.

---

## Root Cause

`Table` finds the blinds and deals cards by who has a seat, not by who has
chips. So a broke player must lose the seat between hands. `SimTable` does that,
and `PokerSession` tells its caller to do it. `Dealer` only left the broke player
out when it counted players. It also had no way back from a failed start.

---

## Fix

`start_hand` calls `Table::eliminate_busted` after it has counted at least two
funded players. If the blinds or the deal fail, it calls `Table::abort_hand` and
puts the button back.

A broke player now loses the seat when the next hand starts. To rebuy, seat the
player again.

---

## Tests Added

| Test name | What it verifies |
|-----------|-----------------|
| `start_hand_leaves_out_a_player_with_no_chips` | the broke player in each of four chairs |
| `a_player_who_busts_is_left_out_of_the_next_hand` | four more hands after a bust |
| `start_hand_without_enough_players_keeps_the_broke_player_seated` | a refused start changes no chair |
| `a_failed_start_hand_returns_the_chips_and_the_button` | an empty deck: chips and button go back |

---

## Prevention

A new way to run hands must clear broke seats before it posts blinds.

---

## Affected Code

| File | Change |
|------|--------|
| `src/casino/dealer.rs` | `start_hand` |
