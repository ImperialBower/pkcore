# EPIC-20: Autonomous Game Loop

> **This EPIC lives in [pkdealer](https://github.com/ImperialBower/pkdealer).**
> Full design and implementation details:
> [`pkdealer/docs/EPIC-20_Autonomous_Game_Loop-CLOSED.md`](https://github.com/ImperialBower/pkdealer/blob/main/docs/EPIC-20_Autonomous_Game_Loop-CLOSED.md)

## Summary

Migrate `pkdealer_service` from `pkcore::Dealer` to `pkcore::PokerSession`,
removing the `unsafe impl Send` workaround and enabling autonomous street
advancement — the service auto-advances streets and ends hands after all
players have acted, without requiring explicit `AdvanceStreet` / `EndHand`
RPC calls from clients.

**Status:** Complete (shipped in pkdealer)  
**Repo:** [ImperialBower/pkdealer](https://github.com/ImperialBower/pkdealer)  
**pkcore dependency:** `PokerSession` (`src/casino/session.rs`), `PlayerAction` (`src/bot/player_action.rs`)
