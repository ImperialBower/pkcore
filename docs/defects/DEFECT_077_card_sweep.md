# Defect: nine faults in the card kernel

**File:** `docs/defects/DEFECT_077_card_sweep.md`  
**Date:** 2026-12-31  
**Severity:** Medium — bad input was accepted with no error  
**Status:** Fixed in `0.28.4`  
**Fixed in:** `0.28.4` (`e8117676`; 8 in `20b784d7`; 9 in `7e19ba20`)  
**Found by:** automated review, in [`TECHNICAL_DEBT.md`](../TECHNICAL_DEBT.md)  
**Root cause analysis:** [RCA_077](RCA_077_card_sweep.md). Faults 8 and 9: [RCA](RCA_077_five_repeated_card.md)

---

## The faults

| # | Fault | Where | Test |
|---|---|---|---|
| 1 | A damaged `Two` loaded as two blank cards. Now it is an error. Two blanks still load | `two.rs` | `deserialize__bad_hand_is_an_error` |
| 2 | `Six` and `Seven` gave a Razz rank to a hand with the same card twice | `six.rs`, `seven.rs` | `razz__a_repeated_card_has_no_rank` (one each) |
| 3 | `Boxes::are_unique` was `false` when a slot was empty | `sliced.rs` | `are_unique__ignores_empty_slots` |
| 4 | `Boxes::box_up_horizontal` dropped leftover cards. Now it gives `Misaligned` | `sliced.rs` | `box_up_horizontal__leftover_card_is_an_error` |
| 5 | `UNIQUE_PER_CARD_2_CARD_HANDS` was 198, the count for a rank. It is 51 | `lib.rs` | `unique_per_card_2_card_hands_is_one_card_with_each_other` |
| 6 | `Rank::rank_bit_flags_pretty_format` showed a decimal number, not bits | `rank.rs` | `rank_bit_flags_pretty_format__shows_bits` |
| 7 | `Cards::as_chunks(0)` and `by_x(0)` on no cards stopped the program | `cards.rs` | `a_chunk_size_of_zero_does_not_panic` |
| 8 | A `Five` with the same card twice loaded with no error. Found by [RCA_077](RCA_077_card_sweep.md) | `five.rs` | `deserialize__repeated_card_is_an_error` |
| 9 | `SortedHeadsUp` loaded with the lower hand first, or with one card in both hands. Both are errors now. Found by [the RCA of fault 8](RCA_077_five_repeated_card.md) | `sorted_heads_up.rs` | `deserialize__impossible_matchup_is_an_error` |

Faults 1, 7, 8 and 9 are the same kind as EPIC-88: bad input must be an error.

## Not fixed here

- **`POSSIBLE_UNIQUE_HOLDEM_HUP_MATCHUPS`** is 1,624,350. That counts each matchup
  two times, once for each order. Without order it is 812,175. The number is in the
  `/deconstruct` files, so a change is a choice.
- **`HandHistory`:** the format version is not checked, `Other` is not a catch-all,
  `Tie` is never written, and half chips are cut. These change the file format.
- `BoxedCards::from_str` turns a bad card into an empty slot.
- `Rank::BLANK` has the same bit as a deuce.
