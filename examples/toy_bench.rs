//! How fast each textbook algorithm solves a toy game.
//!
//! Prints one Markdown table per game: algorithms down, iterations across,
//! exploitability in chips a hand in each cell. Lower is better. `--oracle` adds
//! the numbers of `noambrown/poker_solver` under each row that has them. See
//! `docs/epics/EPIC-128_The_Algorithm_Bench.md`.
//!
//! # Usage
//!
//! ```bash
//! cargo run --features full --example toy_bench -- --game kuhn --algo cfr+ --alternating
//! cargo run --features full --example toy_bench -- --game leduc --oracle
//! ```

use clap::{Parser, ValueEnum};
use pkcore::PKError;
use pkcore::analysis::gto::solver_config::CfrVariant;
use pkcore::analysis::tabular::TabularSolver;
use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
use pkcore::analysis::tabular::convergence::Convergence;
use pkcore::games::extensive::ExtensiveGame;
use pkcore::games::kuhn::KuhnGame;
use pkcore::games::leduc::{LeducGame, LeducRules};
use serde_json::Value;

const ORACLE: &str = include_str!("../tests/fixtures/oracle/toy_convergence.json");

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Game {
    Kuhn,
    /// Bets 1 and 2, the game the reference numbers are for.
    Leduc,
    /// Bets 2 and 4, the published game. It has no reference numbers.
    LeducSouthey,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum Algo {
    Cfr,
    #[value(name = "cfr+")]
    CfrPlus,
    Linear,
    Dcfr,
}

impl Algo {
    fn variant(self) -> CfrVariant {
        match self {
            Algo::Cfr => CfrVariant::Vanilla,
            Algo::CfrPlus => CfrVariant::CfrPlus,
            Algo::Linear => CfrVariant::linear(),
            Algo::Dcfr => CfrVariant::default(),
        }
    }
}

/// Compare equilibrium solvers on Kuhn and Leduc.
#[derive(Debug, Parser)]
#[command(about)]
struct Args {
    /// The game to solve. Without it: kuhn, then leduc.
    #[arg(long, value_enum)]
    game: Option<Game>,
    /// The algorithm to run. Without it: all of them, in both update orders.
    #[arg(long, value_enum)]
    algo: Option<Algo>,
    /// Update one player at a time.
    #[arg(long)]
    alternating: bool,
    /// Print the reference solver's row under each row.
    #[arg(long)]
    oracle: bool,
}

struct Bench {
    configs: Vec<CfrConfig>,
    oracle: Option<Value>,
}

impl Bench {
    fn new(args: &Args) -> Result<Self, serde_json::Error> {
        let algos = args
            .algo
            .map_or_else(|| Algo::value_variants().to_vec(), |algo| vec![algo]);
        let orders = match (args.alternating, args.algo) {
            (true, _) => vec![UpdateOrder::Alternating],
            (false, Some(_)) => vec![UpdateOrder::Simultaneous],
            (false, None) => vec![UpdateOrder::Simultaneous, UpdateOrder::Alternating],
        };
        let mut configs = vec![];
        for algo in algos {
            for order in &orders {
                configs.push(CfrConfig {
                    variant: algo.variant(),
                    order: *order,
                });
            }
        }
        let oracle = if args.oracle {
            Some(serde_json::from_str(ORACLE)?)
        } else {
            None
        };
        Ok(Bench { configs, oracle })
    }

    /// `key` is the game's name in the fixture.
    fn print<G: ExtensiveGame + Clone>(&self, title: &str, key: Option<&str>, game: &G) -> Result<(), PKError> {
        println!("**{title}**");
        println!();
        let header: Vec<String> = Convergence::CHECKPOINTS.iter().map(ToString::to_string).collect();
        println!("| Algorithm | {} |", header.join(" | "));
        println!("|---|{}", "---|".repeat(header.len()));
        for config in &self.configs {
            let mut solver = Cfr::new(game.clone(), config.clone())?;
            let points = Convergence::table(&mut solver, &Convergence::CHECKPOINTS)?;
            let label = solver.label();
            Self::row(&label, points.iter().map(|point| point.gap.exploitability));
            if let (Some(oracle), Some(key)) = (&self.oracle, key)
                && let Some(cells) = oracle["games"][key]["rows"][&label].as_array()
            {
                Self::row(&format!("{label}, oracle"), cells.iter().filter_map(Value::as_f64));
            }
        }
        println!();
        Ok(())
    }

    fn row(label: &str, cells: impl Iterator<Item = f64>) {
        let cells: Vec<String> = cells.map(|cell| format!("{cell:.6}")).collect();
        println!("| {label} | {} |", cells.join(" | "));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let bench = Bench::new(&args)?;
    println!("Exploitability in chips a hand, after this many iterations. Lower is better.");
    println!();
    for game in args
        .game
        .map_or_else(|| vec![Game::Kuhn, Game::Leduc], |game| vec![game])
    {
        match game {
            Game::Kuhn => bench.print("Kuhn", Some("kuhn"), &KuhnGame)?,
            Game::Leduc => {
                let game = LeducGame::new(LeducRules::half_bet())?;
                bench.print("Leduc, half-bet rules", Some("leduc"), &game)?;
            }
            Game::LeducSouthey => bench.print("Leduc, published rules", None, &LeducGame::default())?,
        }
    }
    Ok(())
}
