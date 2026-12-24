//! Leduc hold'em at a glance: the rules, the size of the game, and how far
//! random play is from equilibrium.
//!
//! The twin of `kuhn_tree`. Leduc has thousands of paths, so this prints counts
//! where `kuhn_tree` prints every path. See
//! `docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md`.
//!
//! # Usage
//!
//! ```bash
//! cargo run --features full --example leduc_tree
//! ```

use pkcore::PKError;
use pkcore::games::extensive::{BestResponse, ExtensiveGame, TabularProfile, Turn};
use pkcore::games::leduc::{LeducGame, LeducRules};

/// How many states of each kind a game has.
#[derive(Default)]
struct TreeSize {
    chance: usize,
    decision: usize,
    terminal: usize,
}

impl TreeSize {
    fn count<G: ExtensiveGame>(game: &G) -> Result<Self, PKError> {
        let mut size = TreeSize::default();
        let mut pending = vec![game.root()];
        while let Some(state) = pending.pop() {
            match game.turn(&state) {
                Turn::Chance => {
                    size.chance += 1;
                    pending.extend(game.chance_outcomes(&state).into_iter().map(|(child, _)| child));
                }
                Turn::Player(_) => {
                    size.decision += 1;
                    for action in game.legal_actions(&state) {
                        pending.push(game.apply(&state, action)?);
                    }
                }
                Turn::Terminal => size.terminal += 1,
            }
        }
        Ok(size)
    }
}

struct Report;

impl Report {
    fn print(name: &str, rules: LeducRules) -> Result<(), PKError> {
        let game = LeducGame::new(rules)?;
        let size = TreeSize::count(&game)?;
        let uniform = TabularProfile::uniform(&game)?;
        let gap = BestResponse::nash_gap(&game, &uniform)?;

        println!("═══ {name} ═══");
        println!();
        println!("  Rules             {rules}");
        println!(
            "  States            {} chance, {} decision, {} terminal",
            size.chance, size.decision, size.terminal
        );
        println!("  Information sets  {}", uniform.len());
        println!();
        println!("  If both players act at random:");
        println!("    Best reply as player 0   {:+.6} chips a hand", gap.best_response[0]);
        println!("    Best reply as player 1   {:+.6} chips a hand", gap.best_response[1]);
        println!("    NashConv (the sum)       {:.6}", gap.nash_conv);
        println!("    Exploitability (half)    {:.6}", gap.exploitability);
        println!();
        Ok(())
    }
}

fn main() -> Result<(), PKError> {
    println!("Leduc hold'em: 6 cards (J J Q Q K K), 2 players, 2 rounds, 1 public card.");
    println!("A pair with the public card wins. If there is no pair, the high card wins.");
    println!();
    Report::print("Published game (Southey et al. 2005)", LeducRules::southey())?;
    Report::print("Half-bet game (noambrown/poker_solver)", LeducRules::half_bet())
}
