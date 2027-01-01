//! What each rule of a small poker game does to how solvable it is.
//!
//! Prints one Markdown table per dial. Each row is a game with that one dial
//! moved: how big it is, what it costs to solve, and how many hands the solver
//! needs before its edge shows over luck. See
//! `docs/epics/EPIC-140_The_Solvability_Ladder.md`.
//!
//! # Usage
//!
//! ```bash
//! cargo run --release --features full --example variant_ladder
//! cargo run --release --features full --example variant_ladder -- --dial ranks
//! cargo run --release --features full --example variant_ladder -- --dial cap --target 0.01
//! ```

use clap::{Parser, ValueEnum};
use pkcore::PKError;
use pkcore::analysis::tabular::TabularSolver;
use pkcore::analysis::tabular::cfr::Cfr;
use pkcore::analysis::tabular::solvability::{Solvability, SolvabilityConfig};
use pkcore::games::ladder::{LadderGame, LadderRules};
use pkcore::games::measure::{GameSize, Matchup};

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Dial {
    /// Ranks in the deck, from Kuhn.
    Ranks,
    /// Cards of each rank, from Leduc.
    Copies,
    /// A public card or none, from both.
    Board,
    /// Bets and raises in a round, from Leduc.
    Cap,
    /// Size of the bets, from Leduc.
    Bets,
    All,
}

impl Dial {
    const EACH: [Dial; 5] = [Dial::Ranks, Dial::Copies, Dial::Board, Dial::Cap, Dial::Bets];

    fn selected(self) -> Vec<Dial> {
        match self {
            Dial::All => Self::EACH.to_vec(),
            dial => vec![dial],
        }
    }

    fn title(self) -> &'static str {
        match self {
            Dial::Ranks => "Ranks, from Kuhn",
            Dial::Copies => "Copies of each rank, from Leduc",
            Dial::Board => "Board card, from Kuhn and from Leduc",
            Dial::Cap => "Bets and raises a round, from Leduc",
            Dial::Bets => "Bet sizes, from Leduc",
            Dial::All => "All",
        }
    }

    fn rungs(self) -> Vec<LadderRules> {
        let (kuhn, leduc) = (LadderRules::kuhn(), LadderRules::leduc());
        match self {
            Dial::Ranks => [3, 4, 5, 6, 8, 13].map(|ranks| kuhn.with_ranks(ranks)).to_vec(),
            Dial::Copies => [2, 3, 4].map(|copies| leduc.with_copies(copies)).to_vec(),
            Dial::Board => [kuhn, leduc]
                .into_iter()
                .flat_map(|base| [0, 1].map(|cards| base.with_board_cards(cards)))
                .collect(),
            Dial::Cap => [1, 2, 3, 4].map(|cap| leduc.with_max_bets_per_round(cap)).to_vec(),
            Dial::Bets => [(1, 2), (2, 4), (4, 8)]
                .map(|(small, big)| leduc.with_bets(small, big))
                .to_vec(),
            Dial::All => vec![],
        }
    }
}

/// Compare small poker variants, one rule at a time.
#[derive(Debug, Parser)]
#[command(about)]
struct Args {
    /// The rule to move.
    #[arg(long, value_enum, default_value_t = Dial::All)]
    dial: Dial,
    /// Exploitability to reach, in antes a hand.
    #[arg(long, default_value_t = SolvabilityConfig::default().target)]
    target: f64,
    /// A game with more states than this is counted, not solved.
    #[arg(long, default_value_t = SolvabilityConfig::default().state_limit)]
    state_limit: u64,
}

struct Ladder {
    config: SolvabilityConfig,
}

impl Ladder {
    /// Counting is cheap next to solving, so it goes further.
    const COUNT_FACTOR: u64 = 10;

    const COLUMNS: [&str; 12] = [
        "Rules",
        "Info sets",
        "States",
        "Iterations",
        "States visited",
        "Edge, uniform",
        "Hands, uniform",
        "Edge, early",
        "Hands, early",
        "Mixed",
        "Class",
        "Target",
    ];

    fn header(&self) -> Result<(), PKError> {
        let solver = Cfr::new(LadderGame::default(), Solvability::solver())?.label();
        println!(
            "Solver {solver}, to {} antes a hand, looked at every {} iterations, at most {}.",
            self.config.target, self.config.check_every, self.config.max_iterations
        );
        println!(
            "State limit {}. Edges are in antes a hand. Hands: how many before the edge shows at 95%.",
            self.config.state_limit
        );
        println!();
        Ok(())
    }

    fn table(&self, dial: Dial) -> Result<(), PKError> {
        println!("**{}**", dial.title());
        println!();
        println!("| {} |", Self::COLUMNS.join(" | "));
        println!("|{}", "---|".repeat(Self::COLUMNS.len()));
        for rules in dial.rungs() {
            println!("| {rules} | {} |", self.cells(rules)?.join(" | "));
        }
        println!();
        Ok(())
    }

    fn cells(&self, rules: LadderRules) -> Result<Vec<String>, PKError> {
        let game = LadderGame::new(rules)?;
        match Solvability::measure(&game, self.config) {
            Ok(row) => Ok(Self::solved(&row)),
            Err(PKError::StateLimitReached) => self.unsolved(&game),
            Err(error) => Err(error),
        }
    }

    fn solved(row: &Solvability) -> Vec<String> {
        vec![
            row.size.total_info_sets().to_string(),
            row.size.states().to_string(),
            row.cost.iterations.to_string(),
            row.cost.states_visited.to_string(),
            format!("{:.4}", row.versus_uniform.edge),
            Self::hands(&row.versus_uniform),
            format!("{:.4}", row.versus_early.edge),
            Self::hands(&row.versus_early),
            format!("{:.0}%", row.mixed_share * 100.0),
            row.class().to_string(),
            if row.cost.reached { "reached" } else { "missed" }.to_string(),
        ]
    }

    fn unsolved(&self, game: &LadderGame) -> Result<Vec<String>, PKError> {
        let over = || "over budget".to_string();
        let limit = self.config.state_limit.saturating_mul(Self::COUNT_FACTOR);
        let mut cells = match GameSize::of(game, limit) {
            Ok(size) => vec![size.total_info_sets().to_string(), size.states().to_string()],
            Err(PKError::StateLimitReached) => vec![over(), over()],
            Err(error) => return Err(error),
        };
        cells.resize_with(Self::COLUMNS.len() - 1, over);
        Ok(cells)
    }

    fn hands(matchup: &Matchup) -> String {
        matchup
            .hands_to_show(Matchup::Z_95)
            .map_or_else(|| "never".to_string(), |hands| hands.to_string())
    }
}

fn main() -> Result<(), PKError> {
    let args = Args::parse();
    let ladder = Ladder {
        config: SolvabilityConfig {
            target: args.target,
            state_limit: args.state_limit,
            ..SolvabilityConfig::default()
        },
    };
    ladder.header()?;
    for dial in args.dial.selected() {
        ladder.table(dial)?;
    }
    Ok(())
}
