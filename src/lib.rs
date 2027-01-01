//! # pkcore
//!
//! A comprehensive poker library for Texas Hold'em analysis, evaluation, and game simulation.
//!
//! *ASIDE: This documentation block was originally generated with AI. Required a lot of rework, but it did
//! create an interesting overview.*
//!
//! ## Overview
//!
//! `pkcore` is a high-performance Rust library designed for serious poker analysis and game theory applications.
//! It provides tools for:
//! - Card and deck manipulation with efficient bit representations
//! - Hand evaluation (5-card, 7-card, and 8-or-better low hands)
//! - Heads-up preflop equity calculations with `SQLite` persistence
//! - Game theory optimal (GTO) range analysis and combo breakdowns
//! - Full game simulation with multi-round betting and pot management
//! - Suit-shift analysis for distinct hand pattern recognition
//!
//! ## Core Types
//!
//! ### Cards and Ranks
//!
//! - [`card::Card`] - A single playing card with rank and suit
//!   - Represented internally as a `u32` for efficient bitwise operations
//!   - Supports parsing from strings like "As" and "a♠" for (Ace of Spades) or "2h" for (Two of Hearts)
//!
//! - [`cards::Cards`] - An ordered, deduplicated collection of cards (hands, boards, etc.)
//!   - Built on `IndexSet` for O(1) lookups and preservation of insertion order
//!   - Implements [`Pile`] trait for common card collection operations
//!
//! - [`deck::Deck`] - A shuffleable 52-card deck
//!   - Supports drawing cards and checking remaining inventory
//!
//! - [`rank::Rank`] and [`suit::Suit`] - Card components
//!   - [`rank::Rank`]: Ace through King with utility methods for comparisons and bit patterns
//!   - [`suit::Suit`]: Spades, Hearts, Diamonds, Clubs with shift operations for distinct analysis

//! ## Analysis Module
//!
//! The [`analysis`] module provides sophisticated poker analysis tools:
//!
//! ### Hand Evaluation
//!
//! - [`analysis::evals::Evals`] - Complete hand evaluation results
//!   - 5-card hand rankings with Cactus Kev's evaluator
//!   - 7-card hand analysis (Texas Hold'em)
//!   - 8-or-better low hand qualification
//!   - Hand classifications (pair, two pair, trips, straight, flush, etc.)
//!
//! - [`analysis::the_nuts::TheNuts`] - Nut hand calculations
//!   - Determines the strongest possible hand given community cards
//!   - Supports both high and low hand analysis
//!
//! ### Preflop Equity
//!
//! - [`analysis::store::db::hup::HUPResult`] - Heads-up preflop equity results
//!   - Precomputed matchups between any two starting hands
//!   - Ability to compute odds against more than two players in a hand
//!   - `SQLite` persistence with the `Sqlable` trait
//!   - Configurable database path via `HUPS_DB_PATH` environment variable
//!   - Supports split pot scenarios
//!   - Efficient querying and bulk insertion
//!
//! ### GTO Analysis (WIP)
//!
//! - [`analysis::gto::combo::Combo`] - Individual hand combinations
//! - [`analysis::gto::combo_pairs::ComboPairs`] - Grouped combinations by rank pattern
//! - [`analysis::gto::twos::Twos`] - Two-card hand explosions for range analysis
//! - Range analysis with combo weighting and equity breakdowns
//! - See `examples/gto.rs` for a practical demonstration
//!
//! ## Game Simulation Module (WIP)
//!
//! The [`games`] module provides complete game simulation infrastructure:
//!
//! - **Table Management**: Multi-seat tables with position tracking
//! - **Betting Rounds**: Preflop, Flop, Turn, River with action tracking
//! - **Pot Calculation**: Side pots, main pots, and all-in scenarios
//! - **Player State**: Active, folded, all-in, or busted statuses
//! - **Action History**: Complete hand history tracking
//!
//! ## Key Traits
//!
//! ### Card Collection Operations
//!
//! - [`Pile`] - Common operations for card collections
//!   - Card containment checks
//!   - Combination generation (remaining cards, enumeration)
//!   - Rank and suit extraction
//!   - Uniqueness validation
//!   - Hand evaluation delegation
//!
//! ### Game State and Actions
//!
//! - [`Agency`] - Player action permissions based on game state
//!   - `can_act()` - Can player act at all?
//!   - `can_given()` - Can player do action X given previous action Y?
//!   - `can_given_against()` - Can player respond to opponent's action?
//!
//! - [`Betting`] - Chip management and wagering
//!   - `all_in()` - Wager all remaining chips
//!   - `bet()` - Wager specific amount
//!   - `wins()` - Collect winnings
//!   - Stack size queries
//!
//! ### Hand and Range Analysis
//!
//! - [`GTO`] - Range explosion and combo analysis
//!   - `explode()` - Convert range to all two-card combinations
//!   - `combo_pairs()` - Group combos by rank pattern
//!
//! ### Suit Permutation Analysis
//!
//! - [`SuitShift`] - Suit rotation operations
//!   - `shift_suit_up()` / `shift_suit_down()` - Rotate suits
//!   - `opposite()` - Find suit-shifted equivalent
//!   - Essential for analyzing distinct hand patterns
//!
//! - [`Shifty`] - Comprehensive shift analysis
//!   - `shifts()` - Generate all suit-shifted variants
//!   - `other_shifts()` - Get non-identity shifts
//!   - `is_shift()` - Check if two hands are suit-shifted versions
//!
//! ### Utility Traits
//!
//! - [`Forgiving`] - Graceful parsing with sensible defaults
//!   - `forgiving_from_str()` - Parse with fallback to default
//!   - Reduces error handling boilerplate
//!
//! - [`Plurable`] -  [Pluribus](https://en.wikipedia.org/wiki/Pluribus_(poker_bot)) AI log format parsing
//!   - `from_pluribus()` - Parse hand notation from Pluribus logs
//!
//! - [`SOK`] - Validation checks
//!   - `salright()` - Is this entity in a valid state?
//!
//! ## Constants and Metrics
//!
//! The crate defines comprehensive constants for poker mathematics,
//! based on [Cactus Kev's evaluator](https://suffe.cool/poker/evaluator.html):
//!
//! ### Hand Classification Counts
//!
//! | Hand Type | Unique | Distinct |
//! |-----------|--------|----------|
//! | Straight Flushes | 40 | 10 |
//! | Four of a Kind | 624 | 156 |
//! | Full Houses | 3,744 | 156 |
//! | Flushes | 5,108 | 1,277 |
//! | Straights | 10,200 | 10 |
//! | Three of a Kind | 54,912 | 858 |
//! | Two Pair | 123,552 | 858 |
//! | One Pair | 1,098,240 | 2,860 |
//! | High Card | 1,302,540 | 1,277 |
//!
//! ### Hold'em-Specific Counts
//!
//! - [`UNIQUE_5_CARD_HANDS`] = 2,598,960 - All possible 5-card hands
//! - [`DISTINCT_5_CARD_HANDS`] = 7,462 - Unique hand strengths
//! - [`UNIQUE_2_CARD_HANDS`] = 1,326 - All starting hand combinations
//! - [`DISTINCT_2_CARD_HANDS`] = 169 - Distinct starting hand patterns
//! - [`POSSIBLE_UNIQUE_HOLDEM_HUP_MATCHUPS`] = 1,624,350 - Heads-up preflop scenarios
//!
//! ### Starting Hand Metrics
//!
//! - [`UNIQUE_POCKET_PAIRS`] = 78 - All pocket pair combinations
//! - [`UNIQUE_SUITED_2_CARD_HANDS`] = 312 - All suited combinations
//! - [`UNIQUE_PER_RANK_2_CARD_HANDS`] = 198 - Combinations per specific rank
//! - [`UNIQUE_PER_SUIT_2_CARD_HANDS`] = 585 - Combinations per specific suit
//!
//! ## Error Handling
//!
//! The library uses a comprehensive [`PKError`] enum for all error conditions:
//!
//! - **Card Errors**: `BlankCard`, `InvalidCard`, `DuplicateCard`
//! - **Action Errors**: `InvalidAction`, `ActionIsntFinished`
//! - **Betting Errors**: `InsufficientChips`, `Busted`
//! - **Data Errors**: `NotDealt`, `AlreadyDealt`, `TooManyCards`
//! - **System Errors**: `DBConnectionError`, `SqlError`
//! - **Parsing Errors**: `InvalidCardNumber`, `InvalidRangeIndex`
//!
//! All errors implement `std::error::Error`. `PKError` converts from
//! `std::io::Error` (→ `InvalidIO`) and, with the `store` feature, from
//! `rusqlite::Error` (→ `DBConnectionError`).
//!
//! ## API Stability
//!
//! **The `Display` encodings of cards and hands are a stable wire format.** A
//! card renders as its rank+suit glyph (e.g. `A♠`), and a multi-card hand as
//! space-separated glyphs (e.g. `6♠ 6♥`); every such type round-trips through
//! its `FromStr` (`Two::from_str("6♠ 6♥")`, `Card::from_str("A♠")`, …). These
//! strings are load-bearing: hand-history YAML and the `pkpy` notebooks parse
//! them, so their format is treated as a public contract and will not change
//! within a `0.x` line except in a version that documents the break.
//!
//! The serialized enums (`TableAction`, `ActionType`, `GameType`) and `PKError`
//! are `#[non_exhaustive]` as of 0.2.0: new variants may be added in a minor
//! release, so downstream `match`es on them must include a wildcard arm. Adding
//! a variant is therefore **not** a breaking change; removing or renaming one
//! is. The `serde` representations of the wire enums are part of the same
//! stability promise.
//!
//! ## Database Integration
//!
//! Precomputed heads-up results can be stored in `SQLite`:
//!
//! - **Type**: [`analysis::store::db::hup::HUPResult`]
//! - **Trait**: Implements `Sqlable` for insert/query operations
//! - **Configuration**: Set `HUPS_DB_PATH` environment variable (default: `generated/hups.db`)
//! - **Persistence**: Efficient bulk loading and querying
//! - **Features**: Split pot tracking, win/loss counts
//!
//! Export the variable in your environment (as of 0.2.0 `pkcore` reads it
//! directly with `std::env::var` — the `dotenvy` `.env` loader was removed):
//! ```sh
//! export HUPS_DB_PATH=generated/hups.db
//! ```
//!
//! ## Examples
//!
//! ### Parsing and Evaluating a Hand at the Turn:
//!
//! `cargo run --example simple_eval_example`
//!
//! ```rust
//! use pkcore::prelude::*;
//!
//! // 1st player has A♠ K♥ while 2nd player has 8♦ K♣
//! let hands = HoleCards::from_str("A♠ KH 8♦ K♣").unwrap();
//! let board = Board::from_str("A♣ 8♥ 7♥ 9♠").unwrap();
//! let game = Game::new(hands, board);
//!
//! let case_evals = game.turn_case_evals();
//! let outs = Outs::from(&case_evals);
//!
//!
//! let player1_outs = outs.get(1).unwrap();
//! let player2_outs = outs.get(2).unwrap();
//!
//! // Show the outs for each player
//! println!("Player #1 has {} outs: {}", player1_outs.len(), player1_outs);
//! assert_eq!("K♠ Q♠ J♠ T♠ 7♠ 6♠ 5♠ 4♠ 3♠ 2♠ A♥ Q♥ J♥ T♥ 9♥ 6♥ 5♥ 4♥ 3♥ 2♥ A♦ K♦ Q♦ J♦ T♦ 9♦ 7♦ 6♦ 5♦ 4♦ 3♦ 2♦ Q♣ J♣ T♣ 9♣ 7♣ 6♣ 5♣ 4♣ 3♣ 2♣", player1_outs.to_string());
//! println!("Player #2 has {} outs: {}", player2_outs.len(), player2_outs);
//! assert_eq!("8♠ 8♣", player2_outs.to_string());
//!
//! // Show each players odds of winning against every possible card dealt as well
//! // as their best hand at the turn.
//! game.turn_display_odds().expect("TurnDisplayOdds");
//! ```
//!
//! ### Showing Remaining Card Combinations
//!
//! `cargo run --example simple_collections_example`
//!
//! ```rust
//! use pkcore::prelude::*;
//!
//! let hand: Cards = "As Ks".parse().unwrap();
//! let board: Cards = "Qs Js Ts".parse().unwrap();
//!
//! // Get remaining cards
//! let remaining = hand.remaining_after(&board);
//! println!("Cards left in deck: {}", remaining.len());
//! assert_eq!(47, remaining.len());
//!
//! // Generate combinations
//! for combo in hand.combinations_remaining(2) {
//!     println!("Possible combo: {}", Cards::from(combo));
//! }
//! ```
//!
//! ### Suit-Shift Analysis
//!
//! In order to speed up the brute force analysis of every possible result of two hands playing
//! against each other, I came up with the idea of suit-shifting.
//!
//! See `docs/epics/EPIC-07_Transposition.md` for a detailed description of concept and rationale behind
//! suit shifting.
//!
//! `cargo run --example simple_suit_shift_example`
//!
//! ```rust
//! use pkcore::prelude::*;
//!
//! // Create a heads-up example where player 1 has A♠ K♠ and player 2 has A♥ K♥
//! let hand: SortedHeadsUp = "As Ks Ah kh".parse().unwrap();
//!
//! // Find all suit-shifted variants
//! let all_shifts = hand.shifts();
//! println!("Total variants: {}", all_shifts.len());
//! assert_eq!(6, all_shifts.len());
//!
//! for variant in all_shifts {
//!     println!("{}", variant);
//! }
//! ```
//!
//! returns:
//!
//! ```shell
//! Total variants: 6
//! A♠ K♠ - A♥ K♥
//! A♠ K♠ - A♦ K♦
//! A♥ K♥ - A♦ K♦
//! A♠ K♠ - A♣ K♣
//! A♦ K♦ - A♣ K♣
//! A♥ K♥ - A♣ K♣
//! ```
//!
//! ## Performance Characteristics
//!
//! - **Card Operations**: O(1) lookups via bit representation
//! - **Hand Evaluation**: ~50ns per 5-card hand (Cactus Kev algorithm)
//! - **Combination Generation**: Lazy iteration without pre-allocation
//! - **Memory**: Minimal card representation (~4 bytes per card)
//! - **Database**: Pre-computed results enable instant lookups
//!
//! ## Parallelism
//!
//! The `parallel` feature (off by default since 0.15.0; part of `full`) backs the `par_*` methods on
//! [`Pile`], [`Cards`] and [`Deck`](crate::deck::Deck),
//! and the multi-threaded drivers inside the equity engine, range equity and
//! turn evaluation, with [rayon](https://docs.rs/rayon).
//!
//! **Turn it off for `wasm32-unknown-unknown`.** A browser target has no
//! threads to spawn, so a WASM build that links rayon carries a thread pool
//! that can never run — and the failure shows up at runtime, in the browser,
//! rather than at compile time. The default features leave it off, so a plain
//! dependency is already safe:
//!
//! ```toml
//! pkcore = "0.15"
//! ```
//!
//! With the feature off, `rayon` and `rayon-core` leave the dependency tree
//! entirely and every rayon type leaves the public API — which is what lets a
//! downstream type implement [`Pile`] without pulling in a thread pool. The
//! serial and parallel paths share one definition of the work each item does,
//! so **results are identical either way**; only the wall-clock time differs.
//! `make check-purity` asserts the absence.
//!
//! ### What it costs
//!
//! Release build, Apple M1 (8 cores: 4 performance + 4 efficiency), idle
//! machine, both binaries run back to back:
//!
//! | Workload | `parallel` on | off | speedup |
//! |---|---|---|---|
//! | Exact, flop — 990 runouts, 2 seats | 3.1 ms | 8.8 ms | 2.8× |
//! | Exact, pre-flop — 1.7M runouts, 2 seats | 5.19 s | 16.15 s | 3.1× |
//! | Monte Carlo — 100k samples, 2 seats | 275 ms | 1.03 s | 3.7× |
//! | Monte Carlo — 100k samples, 6 seats | 1.12 s | 3.15 s | 2.8× |
//!
//! (The Monte Carlo rows use 100k samples to match the exact rows' scale; the
//! shipped default is 25,000, roughly a quarter of those times.)
//!
//! About 3×, not 8×. Half the M1's cores are efficiency cores, and the two
//! exact paths bridge a single `Combinations` iterator with
//! `rayon`'s `par_bridge`, so the generator
//! itself stays serial and only the evaluation fans out. The Monte Carlo path
//! splits a plain integer range instead, which is why it scales best.
//!
//! ### Budgeting a browser build
//!
//! A WASM build gets the right-hand column — it always would have, threads or
//! no threads. Serially a Monte Carlo sample costs roughly 10 µs at 2 seats and
//! 32 µs at 6, so the default 25,000 samples
//! ([`EquityOptions::max_samples`](crate::analysis::equity::EquityOptions::max_samples))
//! is about 250 ms heads-up and 600 ms six-way in a browser. That default is
//! honest to the nearest whole percent (~0.7 pp worst case); raise it to
//! 100,000 (~0.3 pp) only if you render a decimal place, and expect ~2.4 s
//! six-way serially if you do.
//!
//! ```
//! # #[cfg(feature = "equity")] {
//! # use pkcore::analysis::equity::{EquityRequest, PlayerSpec};
//! # use pkcore::arrays::two::Two;
//! let mut req = EquityRequest::new(vec![
//!     PlayerSpec::Exact(Two::HAND_AS_AH),
//!     PlayerSpec::Exact(Two::HAND_KS_KH),
//! ]);
//! req.opts.max_samples = 10_000; // ~100 ms serially, ~±1pp
//! # }
//! ```
//!
//! Exact enumeration needs no such care: it is chosen only when the runout
//! space is under
//! [`exact_threshold`](crate::analysis::equity::EquityOptions::exact_threshold)
//! (100,000 by default — a separate knob from `max_samples`, which decides how
//! hard to sample once sampling is chosen), which keeps the flop, turn and
//! river exact and lets the 1.7M-runout pre-flop space fall to sampling.
//!
//! ## Compiler Features
//!
//! The crate uses Clippy's pedantic checking and forbids unsafe unwrap patterns:
//! - `#![warn(clippy::pedantic)]` - Strict code quality checks
//! - `#![warn(clippy::unwrap_used)]` - Unsafe unwrap detection [Thanks Cloudflare!](https://blog.cloudflare.com/18-november-2025-outage/)
//! - `#![warn(clippy::expect_used)]` - Unsafe expect detection
//!
//! Several allowances are configured for practical implementation:
//! - `non_upper_case_globals` - Library constants use camelCase
//! - `clippy::upper_case_acronyms` - Pragmatic acronym naming
//! - Other pragmatic exceptions for macro expansions and inheritance patterns
//!
//! ## Philosophy
//!
//! `pkcore` is built on principles of:
//! - **Correctness**: Comprehensive error handling and validation
//! - **Performance**: Bit-level optimizations where appropriate
//! - **Clarity**: Descriptive naming and extensive documentation
//! - **Testability**: Extensive testing, with strict GitHub actions validation

extern crate core;

use crate::bard::Bard;
use crate::card::Card;
use crate::cards::Cards;
use analysis::evals::Evals;
use analysis::the_nuts::TheNuts;
use itertools::Itertools;
use serde::{Deserialize, Serialize};
use std::borrow::Borrow;
use std::collections::HashSet;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::hash::Hash;

use crate::analysis::gto::combo::Combo;
use crate::analysis::gto::combo_pairs::ComboPairs;
use crate::analysis::gto::twos::Twos;
use crate::prelude::PlayerState;
use crate::rank::Rank;
use crate::ranks::Ranks;
use crate::suit::Suit;
#[cfg(feature = "parallel")]
use rayon::iter::{ParallelBridge, ParallelIterator};
use std::str::FromStr;

#[macro_use]
pub mod macros;
pub mod analysis;
pub mod arrays;
pub mod bard;
pub mod bot;
pub mod card;
pub mod card_number;
pub mod cards;
pub mod cards_cell;
pub mod casino;
pub mod deck;
pub mod games;
pub mod hand_history;
mod lookups;
pub mod play;
#[cfg(feature = "pokerbench")]
pub mod pokerbench;
pub mod prelude;
pub mod rank;
pub mod ranks;
pub mod suit;
pub mod util;

/// Test-only heap-allocation probe.
///
/// Hand evaluation is the innermost loop of equity enumeration, self-play, and
/// the solver, so a stray allocation there is a real defect rather than a style
/// issue — a single `Vec` round-trip costs more than the entire Cactus-Kev
/// lookup it wraps. Timing assertions would be flaky; counting allocations is
/// exact, so the array types assert that property directly.
///
/// The counter is thread-local, so tests running in parallel cannot perturb
/// each other, and both cells are const-initialised so that touching them from
/// inside the allocator cannot itself allocate and recurse.
#[cfg(test)]
pub(crate) mod alloc_probe {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    thread_local! {
        static COUNT: Cell<usize> = const { Cell::new(0) };
        static COUNTING: Cell<bool> = const { Cell::new(false) };
    }

    /// A pass-through allocator that tallies allocations on threads that have
    /// opted in via [`count_allocs`].
    pub(crate) struct Probe;

    unsafe impl GlobalAlloc for Probe {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if COUNTING.try_with(Cell::get).unwrap_or(false) {
                let _ = COUNT.try_with(|c| c.set(c.get().saturating_add(1)));
            }
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) }
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            if COUNTING.try_with(Cell::get).unwrap_or(false) {
                let _ = COUNT.try_with(|c| c.set(c.get().saturating_add(1)));
            }
            unsafe { System.realloc(ptr, layout, new_size) }
        }
    }

    /// Runs `f`, returning its value alongside the number of heap allocations
    /// it made on the calling thread.
    ///
    /// Warm any lazily-initialised statics the closure touches *before*
    /// calling this, or their one-time setup will be counted.
    pub(crate) fn count_allocs<T>(f: impl FnOnce() -> T) -> (T, usize) {
        COUNT.with(|c| c.set(0));
        COUNTING.with(|c| c.set(true));
        let value = f();
        COUNTING.with(|c| c.set(false));
        (value, COUNT.with(Cell::get))
    }
}

#[cfg(test)]
#[global_allocator]
static ALLOC_PROBE: alloc_probe::Probe = alloc_probe::Probe;

// region CONSTANTS

/// See Cactus Kev's explanation of [unique vs. distinct](https://suffe.cool/poker/evaluator.html)
/// Poker hands.
/// TODO: Write on demand tests (ignore) to validate these numbers against our code.
pub const UNIQUE_STRAIGHT_FLUSHES: i32 = 40;
pub const DISTINCT_STRAIGHT_FLUSHES: i32 = 10;
pub const UNIQUE_FOUR_OF_A_KIND: i32 = 624;
pub const DISTINCT_FOUR_OF_A_KIND: i32 = 156;
pub const UNIQUE_FULL_HOUSES: i32 = 3_744;
pub const DISTINCT_FULL_HOUSES: i32 = 156;
pub const UNIQUE_FLUSH: i32 = 5_108;
pub const DISTINCT_FLUSH: i32 = 1_277;
pub const UNIQUE_STRAIGHT: i32 = 10_200;
pub const DISTINCT_STRAIGHT: i32 = 10;
pub const UNIQUE_THREE_OF_A_KIND: i32 = 54912;
pub const DISTINCT_THREE_OF_A_KIND: i32 = 858;
pub const UNIQUE_TWO_PAIR: i32 = 123_552;
pub const DISTINCT_TWO_PAIR: i32 = 858;
pub const UNIQUE_ONE_PAIR: i32 = 1_098_240;
pub const DISTINCT_ONE_PAIR: i32 = 2_860;
pub const UNIQUE_HIGH_CARD: i32 = 1_302_540;
pub const DISTINCT_HIGH_CARD: i32 = 1_277;

pub const UNIQUE_2_CARD_HANDS: usize = 1_326;
pub const UNIQUE_SUITED_2_CARD_HANDS: usize = 312;
pub const UNIQUE_PER_RANK_2_CARD_HANDS: usize = 198; // 6 + (16 x 12) = 198
pub const DISTINCT_PER_RANK_2_CARD_HANDS: usize = 25; // 1 + (2 x 12) = 25

pub const UNIQUE_POCKET_PAIRS: usize = 78; // 13 x 6 = 78
pub const UNIQUE_NON_POCKET_PAIRS: usize = 1_248; // 13 x 6 = 78

pub const UNIQUE_PER_SUIT_2_CARD_HANDS: usize = 585; // TODO: Need to validate

pub const UNIQUE_PER_CARD_2_CARD_HANDS: usize = 51; // one card with each of the other 51

pub const DISTINCT_2_CARD_HANDS: usize = 169;

pub const UNIQUE_5_CARD_HANDS: usize = 2_598_960;
pub const DISTINCT_5_CARD_HANDS: usize = 7_462;
pub const POSSIBLE_UNIQUE_HOLDEM_HUP_MATCHUPS: usize = 1_624_350;

// endregion

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Ord, PartialOrd, Eq, Hash, PartialEq)]
#[non_exhaustive] // 0.2.0: adding a variant is no longer a breaking change for downstream matches.
pub enum PKError {
    ActionIsntFinished,
    AlreadyDealt,
    BlankCard,
    Busted,
    CardNotFound,
    CardCast,
    DBConnectionError,
    DuplicateCard,
    DuplicateAction,
    Fubar,
    Incomplete,
    InvalidAction,
    InvalidAlpha,
    InsufficientChips,
    InsufficientIncrement,
    InvalidBetSize,
    InvalidBinaryFormat,
    InvalidCard,
    InvalidCardNumber,
    InvalidCardCount,
    InvalidComboIndex,
    InvalidFrequency,
    InvalidHand,
    InvalidCardIndex,
    InvalidIO,
    InvalidLength,
    InvalidPermutationIndex,
    InvalidPluribusIndex,
    InvalidPosition,
    InvalidRangeIndex,
    InvalidRankIndex,
    InvalidSeatNumber,
    InvalidShift,
    InvalidTableAction,
    Misaligned,
    NoBlankSlots,
    NoLow,
    NotDealt,
    NotEnoughCards,
    NotEnoughHands,
    PlayerOutOfHand,
    /// EPIC-88: the bytes handed to a `restore` do not decode as a snapshot.
    SnapshotCorrupt,
    /// EPIC-88: a snapshot's `version` tag is not one this build understands.
    /// Checked before any other field is read, so a mismatched payload can
    /// never be half-applied.
    SnapshotVersion {
        found: u16,
        expected: u16,
    },
    SqlError,
    /// A seat acted when another seat owes the action. Carries the seat and
    /// what it tried (EPIC-124a: before 0.25.0 it carried a `TableAction`).
    TableActionOutOfOrder {
        seat: u8,
        attempted: PlayerState,
    },
    TableFull,
    TooManyCards,
    TooManyHands,
    InvalidTwo,
    /// EPIC-30 Phase 3: a raise was attempted on a betting street that has
    /// already hit its per-street raise cap (used by Fixed-Limit variants
    /// where typically 3 raises after the opening bet are permitted).
    RaiseCapReached,
    /// EPIC-30 Phase 3: a raise was attempted to an amount that exceeds
    /// the maximum permitted by the table's
    /// [`BettingStructure`][crate::games::betting_structure::BettingStructure]
    /// — e.g., a FLHE raise that would overshoot the tier increment, or
    /// a PLO raise that exceeds the pot-limit ceiling. All-in raises
    /// bypass this check.
    ExceedsBettingCap,
    /// Chip conservation failed at the end of a hand.
    ///
    /// `expected` is the total recorded before forced bets; `actual` is the
    /// total counted after the pot is distributed. Any non-zero difference
    /// indicates chips were created or destroyed during the hand.
    ChipAuditFailed {
        expected: usize,
        actual: usize,
    },
    /// The Binary Card Map (`generated/bcm.zst`, ~403 MB) could not be loaded —
    /// it is self-generated data that is absent from the published crate.
    ///
    /// Returned by BCM-backed APIs (`SortedHeadsUp::wins` and `StartingHands`
    /// case evals) instead of panicking. Generate the file with
    /// `SevenFiveBCM::generate_bin` and point `PKCORE_75BCM_PATH` at it.
    ///
    /// Both are named as code rather than linked: they live behind the `store`
    /// feature, which stopped being a default in 0.11.0, so an intra-doc link
    /// would fail to resolve in a default `cargo doc` build.
    BcmUnavailable,
    /// The table has more seats than the variant can deal from one deck.
    ///
    /// Seven-Card Stud and Razz deal up to seven cards per player from a
    /// single 52-card deck, so nine seats cannot reach 6th street and the
    /// table is undealable before a card is turned. Returned by
    /// [`Table::stud_hi_from_seats`][crate::casino::table::Table::stud_hi_from_seats]
    /// and [`Table::razz_from_seats`][crate::casino::table::Table::razz_from_seats]
    /// rather than deferring the contradiction to the middle of a hand
    /// (`DEFECT_018`).
    TooManyPlayers,
    /// A `Wins` record whose tie counts differ between the two players it is
    /// being read as — a three-way result fed to a heads-up constructor.
    InconsistentWins,
    /// A lookup named a table id that does not exist.
    TableNotFound,
    /// The requested operation is recognised but not yet implemented.
    ///
    /// Returned by methods whose behaviour is deliberately unfinished (rather
    /// than structurally undefined) so that callers receive a recoverable error
    /// instead of a panic. Contrast with a `todo!()` body — this variant is the
    /// non-panicking replacement for one.
    NotImplemented,
    /// EPIC-93: a replayed action records an amount the engine disagrees with.
    ///
    /// `seat` is the acting seat, `recorded` the amount in the hand history
    /// (rounded down to whole chips) and `engine` the amount the engine would
    /// move: for a call, the chips it adds (a call recorded as either that or
    /// the caller's street total is accepted); for a bet, raise or all-in, the
    /// total the seat has bet on the street after it. Returned by
    /// `HandHistory::replay` before the action is applied.
    ReplayAmountMismatch {
        seat: u8,
        recorded: usize,
        engine: usize,
    },
    /// `DEFECT_051`: a voluntary action was tried when no seat owes one: no hand
    /// is in a betting phase, or the street's betting is already complete.
    NoActionPending,
    /// `DEFECT_051`: TDA 2024 Rule 47-A. The seat already acted and faces only a
    /// short all-in, so the betting is not re-opened for it: call or fold only.
    BettingNotReopened,
    /// `DEFECT_052`: a hand was started while another is in progress. End or
    /// abort the current hand first.
    HandInProgress,
    /// EPIC-140: a game has more states than the caller allowed. Returned by
    /// [`GameSize::of`][crate::games::measure::GameSize::of] instead of a count.
    StateLimitReached,
}

impl Display for PKError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            PKError::ActionIsntFinished => "Action isn't finished Error",
            PKError::AlreadyDealt => "Already dealt Error",
            PKError::BlankCard => "Blank Card Error",
            PKError::Busted => "Player is out of chips",
            PKError::CardCast => "Card Cast Error",
            PKError::CardNotFound => "Card Not Found Error",
            PKError::DBConnectionError => "Unable to connect to DB",
            PKError::DuplicateCard => "Duplicate Card Error",
            PKError::DuplicateAction => "Duplicate Action Error",
            PKError::Fubar => "Unexpected Error",
            PKError::Incomplete => "Incomplete Error",
            PKError::InsufficientChips => "Insufficient chips Error",
            PKError::InsufficientIncrement => "Insufficient increment Error",
            PKError::InvalidAction => "Invalid Action Error",
            PKError::InvalidAlpha => "Invalid alpha: must be in [0, 1/3]",
            PKError::InvalidBetSize => "Invalid bet size: denominator must be non-zero",
            PKError::InvalidBinaryFormat => "Invalid binary format Error",
            PKError::InvalidCard => "Invalid Card Error",
            PKError::InvalidCardNumber => "Invalid Card Number Error",
            PKError::InvalidCardCount => "Invalid Card Count Error",
            PKError::InvalidCardIndex => "Invalid Card Index Error",
            PKError::InvalidComboIndex => "Invalid Combo Index Error",
            PKError::InvalidFrequency => "Invalid frequency: must be in [0.0, 1.0]",
            PKError::InvalidHand => "Invalid Hand Error",
            PKError::InvalidIO => "Invalid IO Error",
            PKError::InvalidLength => "Invalid Length Error",
            PKError::InvalidPermutationIndex => "Invalid Permutation Index Error",
            PKError::InvalidPluribusIndex => "Invalid Pluribus Index Error",
            PKError::InvalidPosition => "Invalid Position Error",
            PKError::InvalidRankIndex => "Invalid Rank Index Error",
            PKError::InvalidRangeIndex => "Invalid Range Index Error",
            PKError::InvalidSeatNumber => "Invalid Seat Number Error",
            PKError::InvalidShift => "Invalid Shift Error",
            PKError::InvalidTableAction => "Invalid Table Action Error",
            PKError::Misaligned => "Misaligned Error",
            PKError::NoBlankSlots => "No Blank Slots Error",
            PKError::NoLow => "No low hand possible Error",
            PKError::NotDealt => "Not Dealt Error",
            PKError::NotEnoughCards => "Not Enough Cards Error",
            PKError::NotEnoughHands => "Not Enough Hands Error",
            PKError::PlayerOutOfHand => "Player is out of hand Error",
            PKError::SnapshotCorrupt => "Snapshot Corrupt Error",
            PKError::SnapshotVersion { found, expected } => {
                &*format!("Snapshot Version Error: found {found}, this build reads {expected}")
            }
            PKError::SqlError => "SQL Error",
            PKError::TableActionOutOfOrder { seat, attempted } => {
                &*format!("Table Action Out of Order Error: Invalid action by Seat {seat}: {attempted}")
            }
            PKError::TableFull => "Table Full Error",
            PKError::TableNotFound => "Table Not Found Error",
            PKError::TooManyCards => "Too Many Cards Error",
            PKError::TooManyHands => "Too Many Hands Error",
            PKError::InvalidTwo => "Invalid Two Error",
            PKError::RaiseCapReached => "Raise cap reached for this street",
            PKError::ExceedsBettingCap => "Raise exceeds betting structure cap",
            PKError::ChipAuditFailed { expected, actual } => {
                &*format!("Chip audit failed: expected {expected} chips, found {actual}")
            }
            PKError::BcmUnavailable => "Binary Card Map data unavailable (set PKCORE_75BCM_PATH)",
            PKError::TooManyPlayers => "Too many players for this game's deck",
            PKError::InconsistentWins => "Wins record is inconsistent: tie counts differ between players",
            PKError::NotImplemented => "Operation not yet implemented",
            PKError::ReplayAmountMismatch { seat, recorded, engine } => {
                &*format!("Replay amount mismatch: seat {seat} records {recorded}, the engine's amount is {engine}")
            }
            PKError::NoActionPending => "No seat owes an action now",
            PKError::BettingNotReopened => "Betting is not re-opened for this seat: call or fold only",
            PKError::HandInProgress => "A hand is in progress: end or abort it first",
            PKError::StateLimitReached => "The game has more states than the limit",
        };
        write!(f, "{msg}")
    }
}

impl Error for PKError {}

#[cfg(all(feature = "store", not(target_arch = "wasm32")))]
impl From<rusqlite::Error> for PKError {
    fn from(err: rusqlite::Error) -> Self {
        log::error!("{err}");
        PKError::DBConnectionError
    }
}

impl From<std::io::Error> for PKError {
    fn from(err: std::io::Error) -> Self {
        // Filesystem/IO failures map to `InvalidIO`, not `DBConnectionError` —
        // the latter is reserved for the `rusqlite` seam above. Conflating the
        // two made a missing YAML file read as a database outage (audit #6 / P6).
        log::error!("{err}");
        PKError::InvalidIO
    }
}

/// # Agency Trait
///
/// Player Agency Action perspectives
///
/// - CAN? Can they act at all? _The current function._
/// - CAN THIS IF THAT? Can they do something given what they did before?
/// - CAN GIVEN? Can they do something given what another player has done?
///
/// This trait is used to establish the contract for when an entity in a game can act, given the
/// `PlayerState` abd the state of the action in the game.
///
/// # Domain
///
/// - **Role:** specification
pub trait Agency {
    /// The perspective on this call is that given this `PlayerState` is any other action possible,
    /// regardless of any other player's state.
    ///
    /// - If `self's PlayerState` is not active, the player cannot act in the hand.
    /// - If `self's PlayerState` is all-in, the player cannot perform any other actions. Their hand and chips are locked.
    #[must_use]
    fn can_act(&self) -> bool;

    fn can_given(&self, next: &PlayerState) -> bool;

    fn can_given_against(&self, next: &PlayerState, other: &PlayerState) -> bool;
}

pub trait Betting {
    /// # Errors
    ///
    /// Returns `PKError::Busted` if there are no chips.
    fn all_in(&mut self) -> Result<Self, PKError>
    where
        Self: Sized;

    /// # Errors
    ///
    /// Returns `PKError::InsufficientChips` if there are insufficient chips.
    fn bet(&mut self, amount: usize) -> Result<Self, PKError>
    where
        Self: Sized;

    fn is_empty(&self) -> bool {
        self.size() == 0
    }

    fn size(&self) -> usize;

    /// Adds the amount of Chips won to the stack. Returns the resulting stack size.
    fn wins(&mut self, winnings: Self) -> usize;
}

pub trait Forgiving: FromStr + Default {
    /// Idea stolen from my `CardPack.rs` library.
    ///
    /// DIARY:
    ///
    /// ```txt
    /// pub trait Forgiving {
    ///     Self::from_str(index).unwrap_or_else(|_| {
    ///         log::warn!("forgiving_from_str(): {index} is invalid. Returning empty Pile.");
    ///         Self::default()
    ///    })
    /// }
    /// ```
    ///
    /// So I ask `CoPilot` how I get the code to compile, and it tells me that I need to
    /// make sure that the implementing struct implements `FromStr` and `Default`. DUMBASS!!!
    /// What TF is your code trying to do? What TWO MOTHER FUCKING THINGS does `Self` require?
    /// Take a minute... use that planet sized brain of yours. Why yes, if you need to use your
    /// structs `from_str`, which comes from implementing the `FromStr` trait, and the `default`,
    /// which requires the... **DRUM ROLL PLEASE** the FUCKING DEFAULT TRAIT **DUN DUN DUNNNN**,
    /// so yes, you need to make sure your implementer needs to have those traits implemented.
    ///
    /// As the great
    /// [Ben Stern](https://www.legacy.com/news/celebrity-deaths/ben-stern-2022-howard-sterns-father/)
    /// once said: "I told you not to be stupid, you moron."
    ///
    /// AI is making you dumber than you already clearly are.
    ///
    /// Perhaps I should implement this trait on myself.
    #[must_use]
    fn forgiving_from_str(index: &str) -> Self {
        Self::from_str(index).unwrap_or_else(|_| {
            log::warn!("forgiving_from_str(): {index} is invalid. Returning empty Pile.");
            Self::default()
        })
    }
}

/// Expands a range into its hole-card combinations.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
pub trait GTO {
    fn combo_pairs(&self) -> ComboPairs {
        let twos = self.explode();
        let mut cps = ComboPairs::default();

        for two in twos {
            let combo = Combo::from(two);
            cps.add(combo, two);
        }
        cps
    }

    fn explode(&self) -> Twos;
}

/// A collection of cards.
///
/// Every type that has this trait can do all of it. What only some types can do
/// is in [`PileAdd`], [`PileSwap`] and [`PileNuts`].
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::prelude::*;
///
/// let five = Five::from_str("A♠ K♠ Q♠ J♠ T♠").unwrap();
/// assert_eq!(five.card_at(1), Some(Card::KING_SPADES));
/// assert_eq!(five.cards().add(Card::NINE_SPADES).len(), 6);
/// ```
///
/// A hand of five has no room for one more card, so this does not compile:
///
/// ```compile_fail,E0599
/// use pkcore::prelude::*;
///
/// let five = Five::from_str("A♠ K♠ Q♠ J♠ T♠").unwrap();
/// let six = five.add(Card::NINE_SPADES);
/// ```
pub trait Pile {
    /// This code is cribbed from [`oli_obk`](https://stackoverflow.com/a/46766782/1245251).
    fn are_unique(&self) -> bool {
        let v = self.to_vec();
        !(1..v.len()).any(|i| v[i..].contains(&v[i - 1]))
    }

    fn bard(&self) -> Bard {
        Bard::from(self.to_vec())
    }

    /// The card at `index`, in the order of [`Pile::to_vec`].
    fn card_at(self, index: usize) -> Option<Card>
    where
        Self: Sized,
    {
        self.to_vec().get(index).copied()
    }

    fn cards(&self) -> Cards {
        Cards::from(self.to_vec())
    }

    /// The same cards, without their frequency bits.
    ///
    /// Will this work? Can I create a self-referential clean? Only one way to find out...
    ///
    /// *NARRATOR:* _The answer is yes._
    #[must_use]
    fn clean(&self) -> Self;

    /// > This is a bit of a hack. I'm not sure if I should be doing this. I'm going to try it and
    ///
    /// Why TF is copilot using this tone for its suggested documentation???
    ///
    /// This method takes a `Pile` of `Cards` and does a bitwise OR on all of the `Cards` in the
    /// `pile`, returning a single `u32`.
    ///
    /// The initial goal of this method is for use in 8 or Better hand evals where all that matters
    /// us the `Rank` of the cards.
    #[must_use]
    fn collapse(&self) -> u32 {
        self.to_vec().iter().fold(0, |acc, card| acc | card.as_u32())
    }

    /// If I can move logic to a trait that can be automatically reusable by other implementations
    /// that I do it. A strict TDD person could argue that you shouldn't do this unless you have
    /// a need for more than one use case that demands it. As an anti-fundamentalist, when I see
    /// these moments of beauty, I do them. It simplifies my code, and I have a good enough feel
    /// for the domain at this point to know that it will come in handy later.
    ///
    /// On the clock, you will have a lot of these programming theological debates. I generally let
    /// them win. You learn a lot trying to walk in a fundamentalist's shoes. The have a clarity of
    /// purpose that is cleansing. How can you understand when to bend the rules, if you haven't
    /// tried living with them? A lot of times, when pairing with someone who hasn't had much
    /// experience I will play by TDD
    /// [Queensbury rules](https://en.wikipedia.org/wiki/Marquess_of_Queensberry_Rules) so that they
    /// will have a good understanding of the technique. In times of darkness, test driving is one
    /// of your most trusted tools; much more important that the understanding of any specific
    /// programming language.
    ///
    /// **Breakdown strict TDD**
    fn combinations_after(&self, k: usize, cards: &Cards) -> impl Iterator<Item = Vec<Card>> {
        log::debug!("Pile.combinations_after(k: {k} cards: {cards})");
        // `.0.into_iter()` moves the pile into the iterator. With a concrete
        // return type the ownership was implicit; `impl Iterator` captures
        // lifetimes, so a borrow of the temporary would not outlive the call.
        self.remaining_after(cards).0.into_iter().combinations(k)
    }

    fn combinations_remaining(&self, k: usize) -> impl Iterator<Item = Vec<Card>> {
        log::debug!("Pile.combinations_after(k: {k})");
        self.remaining().0.into_iter().combinations(k)
    }

    /// The parallel twin of
    /// [`combinations_remaining`](Self::combinations_remaining).
    ///
    /// Requires the `parallel` feature. Without it this method is absent and
    /// `Pile` carries no `rayon` types at all, which is what makes the trait
    /// implementable without pulling in a thread pool. See the [notes on
    /// parallelism](crate#parallelism).
    #[cfg(feature = "parallel")]
    fn par_combinations_remaining(&self, k: usize) -> impl ParallelIterator<Item = Vec<Card>> {
        log::debug!("Pile.combinations_after(k: {k})");
        self.remaining().0.into_iter().combinations(k).par_bridge()
    }

    /// Tried refactoring this as `self.cards().index_set().contains(card)`, but it broke a lot of
    /// negative tests, since it just stripped out `Card::BLANK`.
    fn contains(&self, card: &Card) -> bool {
        self.to_vec().contains(card)
    }

    fn contains_blank(&self) -> bool {
        self.contains(&Card::BLANK)
    }

    fn enumerate_after(&self, k: usize, cards: &Cards) -> impl Iterator<Item = (usize, Vec<Card>)> {
        log::info!("Pile.enumerate_after(k: {k} cards: {cards})");
        self.remaining_after(cards).0.into_iter().combinations(k).enumerate()
    }

    fn enumerate_remaining(&self, k: usize) -> impl Iterator<Item = (usize, Vec<Card>)> {
        log::info!("Pile.enumerate_after(k: {k})");
        self.combinations_remaining(k).enumerate()
    }

    fn get_rank_bits(&self) -> u16 {
        self.ranks().sum_or()
    }

    fn how_many(&self, cards: &Cards) -> usize {
        cards.to_vec().iter().filter(|card| self.contains(card)).count()
    }

    fn common(&self, cards: &Cards) -> Cards {
        // let v = self.to_vec().iter().filter(|card| {
        //     let contains = cards.contains(card);
        //     println!("{} contains {}? {}", self.cards(), card, contains);
        //
        //     contains
        //
        // }).cloned().collect::<Vec<Card>>();
        //
        // Cards::from(v)

        Cards::from(
            cards
                .to_vec()
                .iter()
                .filter(|card| self.contains(card))
                .copied()
                .collect::<Vec<Card>>(),
        )
    }

    /// This feels like the best name for this functionality. If a `Pile` doesn't contain
    /// a blank card, and all of the cards are unique, that it has been dealt.
    fn is_dealt(&self) -> bool {
        self.are_unique() && !self.contains_blank()
    }

    fn remaining(&self) -> Cards {
        log::debug!("Pile.remaining()");
        Cards::deck_minus(&self.cards())
    }

    fn remaining_after(&self, cards: &Cards) -> Cards {
        log::debug!("Pile.remaining_after(cards: {cards})");
        let mut held = self.cards();
        held.insert_all(cards);
        Cards::deck_minus(&held)
    }

    /// Returns the `Ranks` vector struct for the `Pile`.
    fn ranks(&self) -> Ranks {
        Ranks::from(self.to_vec().iter().map(Card::get_rank).collect::<Vec<Rank>>())
    }

    fn ranks_index(&self) -> String {
        self.to_vec()
            .iter()
            .map(|card| card.get_rank().to_char())
            .collect::<String>()
    }

    fn suits(&self) -> HashSet<Suit> {
        self.to_vec().iter().map(Card::get_suit).collect::<HashSet<Suit>>()
    }

    fn to_eight_or_better_bits(&self) -> u8 {
        self.cards()
            .iter()
            .fold(0, |acc, card| acc | card.get_rank().to_eight_or_better_lo_bit())
    }

    fn to_vec(&self) -> Vec<Card>;
}

/// A [`Pile`] with room for more cards.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::prelude::*;
///
/// let cards = Cards::from_str("A♠ K♠").unwrap();
/// assert_eq!(cards.add(Card::QUEEN_SPADES).to_string(), "A♠ K♠ Q♠");
/// ```
pub trait PileAdd: Pile {
    /// These cards and the cards of `other`.
    #[must_use]
    fn add<P: Pile>(&self, other: P) -> Self
    where
        Self: Sized;
}

/// A [`Pile`] that can change one card for another in place.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::prelude::*;
///
/// let mut cards = Cards::from_str("A♠ K♠").unwrap();
/// assert_eq!(cards.swap(1, Card::QUEEN_SPADES), Some(Card::KING_SPADES));
/// assert_eq!(cards.swap(2, Card::JACK_SPADES), None);
/// assert_eq!(cards.to_string(), "A♠ Q♠");
/// ```
pub trait PileSwap: Pile {
    /// Puts `card` at `index` and gives back the card that was there. `None`, and
    /// no change, if there is no such place.
    fn swap(&mut self, index: usize, card: Card) -> Option<Card>;
}

/// A [`Pile`] with a list of the best hands that it can become.
///
/// # Domain
///
/// - **Role:** specification
///
/// # Examples
///
/// ```
/// use pkcore::prelude::*;
///
/// let flop = Three::from_str("A♠ K♠ Q♠").unwrap();
/// assert_eq!(flop.evals().to_vec().first(), flop.the_nuts().to_evals().to_vec().first());
/// ```
pub trait PileNuts: Pile {
    /// The hands that more cards can make from this pile, the best one first. It
    /// is empty if a card is blank or there twice.
    fn the_nuts(&self) -> TheNuts;

    /// [`PileNuts::the_nuts`], as a list.
    fn evals(&self) -> Evals {
        self.the_nuts().to_evals()
    }
}

/// The name of this trait is a pun on pluribus, which is the name of the poker AI group.
///
/// # Domain
///
/// - **Role:** translator (DDD: anticorruption layer)
pub trait Plurable {
    /// Converts a part of the Pluribus log format
    ///
    /// # Errors
    ///
    /// Throws a `PKError` if the string isn't formatted correctly or the length isn't correct.
    fn from_pluribus(s: &str) -> Result<Self, PKError>
    where
        Self: Sized;
}

/// The other half of [`Plurable`]. *E pluribus unum* — out of many, one:
/// `Plurable` takes one Pluribus string apart, `Unumable` puts one back
/// together.
///
/// Kept as a sibling trait rather than a second method on [`Plurable`] so that
/// "can be read" and "can be written" stay separately provable, and so no
/// existing implementor is broken by a new required method.
///
/// # Domain
///
/// - **Role:** translator (DDD: anticorruption layer)
pub trait Unumable {
    /// Renders `self` as its fragment of a Pluribus log line.
    ///
    /// Infallible by construction: every implementor is a valid poker object,
    /// and every valid poker object has a rendering. Blank cards are the one
    /// wrinkle, and they are *elided*, not errors — see
    /// [`Board`](crate::play::board::Board).
    #[must_use]
    fn to_pluribus(&self) -> String;
}

// https://en.wikipedia.org/wiki/Se%C3%B1or_Wences#Catchphrases
/// The more I think about this, the more I feel like this is me avoiding the best practice
/// of returning `Result` and `Option`. I'm worried about speed, but that's probably Knuth's
/// dreaded [premature optimization](http://wiki.c2.com/?PrematureOptimization).
///
/// # Domain
///
/// - **Role:** specification
pub trait SOK {
    fn salright(&self) -> bool;
}

/// Spades to Hearts to Diamonds to Clubs.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
pub trait SuitShift {
    #[must_use]
    fn shift_suit_down(&self) -> Self;

    #[must_use]
    fn shift_suit_up(&self) -> Self;

    /// I don't trust this concept. Up and down are straightforward, but not this
    /// I need to do a deep dive into unique and distinct patterns.
    #[must_use]
    fn opposite(&self) -> Self;
}

/// Finds the suit-shifted equivalents of a value.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
pub trait Shifty {
    #[must_use]
    fn is_shift(&self, other: Box<Self>) -> bool
    where
        Self: Sized,
        Self: Eq,
        Self: Hash,
    {
        self.shifts().contains(other.borrow())
    }

    /// ```txt
    /// #[must_use]
    ///     fn other_shifts(&self) -> HashSet<Self>
    ///     where
    ///         Self: Sized,
    ///         Self: Eq,
    ///         Self: Hash,
    ///         Self: std::fmt::Display,
    ///     {
    ///         let mut hs = HashSet::new();
    ///         let original = *self;
    ///         let mut shifted = *self;
    ///         /// Tbe original version of this section has a flaw. It adds itself back if there is a gap. We
    ///         /// Need to fix that.
    ///         //
    ///         /// ```
    ///         /// for _ in 1..=3 {
    ///         ///   shifty = shifty.shift_suit_up();
    ///         ///   hs.insert(shifty);
    ///         /// }
    ///         /// ````
    ///         for _ in 1..=3 {
    ///             shifted = shifted.shift_suit_up();
    ///             if shifted != original {
    ///                 hs.insert(shifted);
    ///             }
    ///         }
    ///
    ///         hs
    ///     }
    /// ```
    #[must_use]
    fn other_shifts(&self) -> HashSet<Self>
    where
        Self: Sized,
        Self: Eq,
        Self: Hash,
        Self: Display,
    {
        let mut shifts = self.shifts();
        shifts.remove(self);
        shifts
    }

    /// Returns a `HashSet` of the possible suit shifts. I'm thinking that I want to add this to the
    /// `SuitShift` trait. This would require that the trait would need Copy as a
    /// [supertrait](https://doc.rust-lang.org/book/ch19-03-advanced-traits.html#using-supertraits-to-require-one-traits-functionality-within-another-trait).
    ///
    /// I've never used a supertrait before. This should be fun.
    ///
    /// Firs, let's implement it on `SuitShift` without changing anything, and then we'll see if
    /// we can make this method apply to any struct that implements the trait.
    ///
    /// Adding the supertrait was easy:
    ///
    /// ```txt
    /// pub trait SuitShift: Copy {
    ///     #[must_use]
    ///     fn shift_suit_down(&self) -> Self;
    ///
    ///     #[must_use]
    ///     fn shift_suit_up(&self) -> Self;
    ///
    ///     #[must_use]
    ///     fn opposite(&self) -> Self;
    /// }
    /// ```
    ///
    /// But that won't work:
    ///
    /// ```txt
    /// error[E0277]: the trait bound `Cards: std::marker::Copy` is not satisfied
    ///    --> src/cards.rs:640:20
    ///     |
    /// 640 | impl SuitShift for Cards {
    ///     |                    ^^^^^ the trait `std::marker::Copy` is not implemented for `Cards`
    ///     |
    /// note: required by a bound in `SuitShift`
    ///    --> src/lib.rs:183:22
    ///     |
    /// 183 | pub trait SuitShift: Copy {
    ///     |                      ^^^^ required by this bound in `SuitShift`
    /// ```
    ///
    /// `Cards` doesn't implement `Copy`, and since it's an `IndexSet`, it isn't going to. Back to
    /// the drawing board.
    ///
    /// How about we create a trait called `Shifty`, and make `SuitShift` its supertrait? Something like:
    ///
    /// ```txt
    /// use std::collections::HashSet;
    /// use pkcore::SuitShift;
    /// pub trait Shifty: SuitShift {
    ///     #[must_use]
    ///     fn shifts(&self) -> HashSet<Self>;
    /// }
    /// ```
    ///
    /// Nope. Strike two!
    ///
    /// ```txt
    /// error[E0277]: the size for values of type `Self` cannot be known at compilation time
    ///    --> src/arrays/matchups/sorted_heads_up.rs:151:25
    ///     |
    /// 9   |     fn shifts(&self) -> HashSet<Self>;
    ///     |                         ^^^^^^^^^^^^^ doesn't have a size known at compile-time
    ///     |
    /// note: required by a bound in `HashSet`
    ///    --> ~/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/collections/hash/set.rs:106:20
    ///     |
    /// 106 | pub struct HashSet<T, S = RandomState> {
    ///     |                    ^ required by this bound in `HashSet`
    /// help: consider further restricting `Self`
    ///     |
    /// 9   |     fn shifts(&self) -> HashSet<Self> where Self: Sized;
    ///     |                                       +++++++++++++++++
    ///
    /// error: aborting due to previous error
    /// ```
    ///
    ///  Wonder if its recommendations will work?
    ///
    /// ```
    /// use std::collections::HashSet;
    /// use pkcore::SuitShift;
    /// pub trait Shifty: SuitShift {
    ///     #[must_use]
    ///     fn shifts(&self) -> HashSet<Self> where Self: Sized;
    /// }
    /// ```
    ///
    /// 💥! That compiles! But... will it actually work?
    ///
    /// First, we'll need to rewrite shifts into the trait, and then swap it out inside here.
    ///
    /// ```txt
    /// use std::collections::HashSet;
    /// use pkcore::SuitShift;
    /// pub trait Shifty: SuitShift {
    ///     #[must_use]
    ///     fn shifts(&self) -> HashSet<Self> where Self: Sized {
    ///         let mut hs = HashSet::new();
    ///         let mut shifty = *self;
    ///         hs.insert(shifty);
    ///         for _ in 1..=3 {
    ///             shifty = shifty.shift_suit_up();
    ///             hs.insert(shifty);
    ///         }
    ///
    ///         hs
    ///     }
    /// }
    /// ```
    ///
    /// Nope... but we're getting closer...
    ///
    /// ```txt
    /// error[E0277]: the trait bound `Self: std::cmp::Eq` is not satisfied
    ///    --> src/lib.rs:200:12
    ///     |
    /// 200 |         hs.insert(shifty);
    ///     |            ^^^^^^ the trait `std::cmp::Eq` is not implemented for `Self`
    ///     |
    /// note: required by a bound in `HashSet::<T, S>::insert`
    ///    --> ~/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/collections/hash/set.rs:428:8
    ///     |
    /// 428 |     T: Eq + Hash,
    ///     |        ^^ required by this bound in `HashSet::<T, S>::insert`
    /// ...
    /// 887 |     pub fn insert(&mut self, value: T) -> bool {
    ///     |            ------ required by a bound in this associated function
    /// help: consider further restricting `Self`
    /// ```
    ///
    /// Adding that we get
    ///
    /// ```txt
    /// error[E0277]: the trait bound `Self: Hash` is not satisfied
    ///    --> src/lib.rs:200:12
    ///     |
    /// 200 |         hs.insert(shifty);
    ///     |            ^^^^^^ the trait `Hash` is not implemented for `Self`
    ///     |
    /// note: required by a bound in `HashSet::<T, S>::insert`
    ///    --> ~/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/collections/hash/set.rs:428:13
    ///     |
    /// 428 |     T: Eq + Hash,
    ///     |             ^^^^ required by this bound in `HashSet::<T, S>::insert`
    /// ...
    /// 887 |     pub fn insert(&mut self, value: T) -> bool {
    ///     |            ------ required by a bound in this associated function
    /// help: consider further restricting `Self`
    ///     |
    /// 197 |     fn shifts(&self) -> HashSet<Self> where Self: Sized, Self: std::cmp::Eq, Self: Hash {
    ///     |                                                                            ++++++++++++
    /// ```
    ///
    /// Still no.
    ///
    /// ```txt
    /// error[E0507]: cannot move out of `*self` which is behind a shared reference
    ///    --> src/lib.rs:200:26
    ///     |
    /// 200 |         let mut shifty = *self;
    ///     |                          ^^^^^ move occurs because `*self` has type `Self`, which does not implement the `Copy` trait
    ///     |
    /// help: consider removing the dereference here
    ///     |
    /// 200 -         let mut shifty = *self;
    /// 200 +         let mut shifty = self;
    /// ```
    ///
    /// So let's add the Copy trait as a supertrait of `Shifty`.
    ///
    /// ```
    /// use std::collections::HashSet;
    /// use std::hash::Hash;
    /// use pkcore::SuitShift;
    /// pub trait Shifty: SuitShift + Copy {
    ///     #[must_use]
    ///     fn shifts(&self) -> HashSet<Self> where Self: Sized, Self: std::cmp::Eq, Self: Hash {
    ///         let mut hs = HashSet::new();
    ///         let mut shifty = *self;
    ///         hs.insert(shifty);
    ///         for _ in 1..=3 {
    ///             shifty = shifty.shift_suit_up();
    ///             hs.insert(shifty);
    ///         }
    ///
    ///         hs
    ///     }
    /// }
    /// ```
    ///
    /// 💥💥💥! It compiles! We're back in business. Still, we don't know if it will actually work.
    /// Let's swap out the function for the trait and see what transpires, shall we.
    ///
    /// ```txt
    /// error[E0599]: no method named `shifts` found for reference `&SortedHeadsUp` in the current scope
    ///    --> examples/hup.rs:277:34
    ///     |
    /// 277 |         let possible_sorts = shu.shifts();
    ///     |                                  ^^^^^^
    ///     |
    ///     = help: items from traits can only be used if the trait is in scope
    /// help: the following trait is implemented but not in scope; perhaps add a `use` for it:
    ///     |
    /// 1   + use pkcore::Shifty;
    ///     |
    /// help: there is a method with a similar name
    ///     |
    /// 277 |         let possible_sorts = shu.old_shifts();
    ///     |                                  ~~~~~~~~~~
    /// ```
    ///
    /// Gonna need to import the trait for the code that was using our `shifts()` method.
    ///
    /// Tests pass... let's see if `examples/hup.rs` still does its magic.
    ///
    /// Still works, although to be fair we've never ran it through an entire run. I'm going to
    /// check it out in a different location from this point and let hup run to see what happens
    /// when we get all the way to the end. At the same time I'm going to refactor the code so
    /// that it works on a smaller sample so we can get faster feedback.
    ///
    /// Here's the original version of the function for reference:
    ///
    /// ```txt
    ///     #[must_use]
    ///     pub fn shifts(&self) -> HashSet<Self> {
    ///         let mut v = HashSet::new();
    ///         let mut shifty = *self;
    ///         v.insert(shifty);
    ///
    ///         for _ in 1..=3 {
    ///             shifty = shifty.shift_suit_up();
    ///             v.insert(shifty);
    ///         }
    ///
    ///         v
    ///     }
    /// ```
    ///
    /// ## UPDATE: Type X DEFECT
    ///
    /// We're going to retire all of the trait implementations. They are based on
    /// flawed logic, that simply rotating the suits will return all the shifts.
    ///
    /// ```txt
    /// #[must_use]
    ///     fn shifts(&self) -> HashSet<Self>
    ///     where
    ///         Self: Sized,
    ///         Self: Eq,
    ///         Self: Hash,
    ///         Self: std::fmt::Display,
    ///     {
    ///         let mut hs = HashSet::new();
    ///         let shifty = *self;
    ///         hs.insert(shifty);
    ///         hs.extend(self.other_shifts());
    ///         hs
    ///     }
    /// ```
    fn shifts(&self) -> HashSet<Self>
    where
        Self: Sized;
}

#[cfg(test)]
mod lib_tests {
    use super::*;

    // Minimal Betting implementor for testing the default is_empty method.
    struct TestStack {
        chips: usize,
    }

    impl Betting for TestStack {
        fn all_in(&mut self) -> Result<Self, PKError>
        where
            Self: Sized,
        {
            let amount = self.chips;
            self.chips = 0;
            Ok(TestStack { chips: amount })
        }

        fn bet(&mut self, amount: usize) -> Result<Self, PKError>
        where
            Self: Sized,
        {
            if amount > self.chips {
                return Err(PKError::InsufficientChips);
            }
            self.chips -= amount;
            Ok(TestStack { chips: amount })
        }

        fn size(&self) -> usize {
            self.chips
        }

        fn wins(&mut self, winnings: Self) -> usize {
            self.chips += winnings.chips;
            self.chips
        }
    }

    #[test]
    fn unique_per_card_2_card_hands_is_one_card_with_each_other() {
        let with_ace = Cards::deck()
            .combinations(2)
            .filter(|pair| pair.contains(&Card::ACE_SPADES))
            .count();
        assert_eq!(UNIQUE_PER_CARD_2_CARD_HANDS, with_ace);
    }

    #[test]
    fn betting_is_empty_when_zero() {
        assert!(TestStack { chips: 0 }.is_empty());
    }

    #[test]
    fn betting_is_empty_when_nonzero() {
        assert!(!TestStack { chips: 100 }.is_empty());
    }

    // Minimal Shifty implementor for testing the default is_shift method.
    #[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
    struct TestShifty(u8);

    impl Shifty for TestShifty {
        fn shifts(&self) -> HashSet<Self>
        where
            Self: Sized,
        {
            let mut hs = HashSet::new();
            hs.insert(*self);
            hs.insert(TestShifty(self.0.wrapping_add(1)));
            hs
        }
    }

    #[test]
    fn shifty_is_shift_true() {
        let a = TestShifty(5);
        let b = TestShifty(6);
        assert!(a.is_shift(Box::new(b)));
    }

    #[test]
    fn shifty_is_shift_false() {
        let a = TestShifty(5);
        let c = TestShifty(0);
        assert!(!a.is_shift(Box::new(c)));
    }

    #[test]
    fn pkerror_display() {
        assert_eq!("Too Many Cards Error", PKError::TooManyCards.to_string());
        assert_eq!("Not Enough Cards Error", PKError::NotEnoughCards.to_string());
        assert_eq!("Duplicate Card Error", PKError::DuplicateCard.to_string());
        assert_eq!(
            "Invalid frequency: must be in [0.0, 1.0]",
            PKError::InvalidFrequency.to_string()
        );
    }

    #[test]
    fn pkerror_display_defect_051_variants() {
        assert_eq!("No seat owes an action now", PKError::NoActionPending.to_string());
        assert_eq!(
            "Betting is not re-opened for this seat: call or fold only",
            PKError::BettingNotReopened.to_string()
        );
    }

    #[test]
    fn pkerror_display_table_action_out_of_order() {
        assert_eq!(
            "Table Action Out of Order Error: Invalid action by Seat 2: Check",
            PKError::TableActionOutOfOrder {
                seat: 2,
                attempted: PlayerState::Check,
            }
            .to_string()
        );
    }

    #[test]
    fn pkerror_display_hand_in_progress() {
        assert_eq!(
            "A hand is in progress: end or abort it first",
            PKError::HandInProgress.to_string()
        );
    }

    #[test]
    fn pkerror_display_state_limit_reached() {
        assert_eq!(
            "The game has more states than the limit",
            PKError::StateLimitReached.to_string()
        );
    }

    #[test]
    fn pkerror_display_replay_amount_mismatch() {
        let error = PKError::ReplayAmountMismatch {
            seat: 4,
            recorded: 26_000,
            engine: 18_000,
        };
        assert_eq!(
            "Replay amount mismatch: seat 4 records 26000, the engine's amount is 18000",
            error.to_string()
        );
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod lib__pile_tests {
    use super::*;
    use crate::arrays::hole_cards::twos::StartingHands;
    use crate::arrays::matchups::sorted_heads_up::SortedHeadsUp;
    use crate::arrays::sliced::BoxedCards;
    use crate::arrays::{five::Five, four::Four, seven::Seven, six::Six, three::Three, two::Two};
    use crate::cards_cell::CardsCell;
    use crate::games::omaha::OmahaHigh;
    use crate::play::{board::Board, hole_cards::HoleCards};

    struct Fixture;

    impl Fixture {
        const PLAIN: [Card; 7] = [
            Card::ACE_SPADES,
            Card::KING_HEARTS,
            Card::QUEEN_DIAMONDS,
            Card::JACK_CLUBS,
            Card::TEN_SPADES,
            Card::NINE_HEARTS,
            Card::EIGHT_DIAMONDS,
        ];

        fn marked<const N: usize>() -> [Card; N] {
            std::array::from_fn(|place| Self::PLAIN[place].frequency_paired())
        }

        /// `card_at` follows `to_vec`, and `clean` keeps each card but not its mark.
        fn check<P: Pile + Clone>(pile: P, size: usize) {
            let name = std::any::type_name::<P>();
            let cards = pile.to_vec();
            assert_eq!(cards.len(), size, "{name}");
            for (place, card) in cards.iter().enumerate() {
                assert_eq!(pile.clone().card_at(place), Some(*card), "{name}");
            }
            assert_eq!(pile.clone().card_at(size), None, "{name}");
            assert_ne!(cards[0], cards[0].clean(), "{name} starts with a mark");
            let cleaned: Vec<Card> = cards.iter().map(Pile::clean).collect();
            assert_eq!(pile.clean().to_vec(), cleaned, "{name}");
        }
    }

    #[test]
    fn every_pile_gives_a_card_by_its_place_and_can_be_cleaned() {
        let four = Fixture::marked::<4>();
        let twos = [Two::from([four[0], four[1]]), Two::from([four[2], four[3]])];
        Fixture::check(twos[0], 2);
        Fixture::check(Three::from(Fixture::marked()), 3);
        Fixture::check(Four::from(Fixture::marked()), 4);
        Fixture::check(Five::from(Fixture::marked()), 5);
        Fixture::check(Six::from(Fixture::marked()), 6);
        Fixture::check(Seven::from(Fixture::marked()), 7);
        Fixture::check(Board::from(Fixture::marked()), 5);
        Fixture::check(OmahaHigh::from(Fixture::marked()), 4);
        Fixture::check(HoleCards::from(twos.to_vec()), 4);
        Fixture::check(StartingHands::from(twos), 4);
        Fixture::check(SortedHeadsUp::new(twos[0], twos[1]), 4);
        Fixture::check(BoxedCards::from(Fixture::marked::<5>().to_vec()), 5);
        Fixture::check(Cards::from(Fixture::marked::<5>().to_vec()), 5);
        Fixture::check(CardsCell::from(Fixture::marked::<5>().to_vec()), 5);
    }

    #[test]
    fn add__keeps_what_is_there() {
        let ace = Cards::from(vec![Card::ACE_SPADES]);
        assert_eq!(ace.add(Card::KING_HEARTS).to_string(), "A♠ K♥");
        assert_eq!(
            Bard::ACE_SPADES.add(Card::KING_HEARTS),
            Bard::ACE_SPADES | Bard::KING_HEARTS
        );
    }

    #[test]
    fn evals__is_the_list_of_the_nuts() {
        let flop = Three::from([Card::ACE_SPADES, Card::KING_SPADES, Card::QUEEN_SPADES]);
        assert_eq!(flop.evals().to_vec(), flop.the_nuts().to_evals().to_vec());
        assert!(!flop.evals().to_vec().is_empty());
        assert!(Three::default().evals().to_vec().is_empty());
    }
}
