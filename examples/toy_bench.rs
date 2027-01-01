//! How fast each textbook algorithm solves a toy game.
//!
//! Prints one Markdown table per game: algorithms down, iterations across,
//! exploitability in chips a hand in each cell. Lower is better. `--oracle` adds
//! the numbers of `noambrown/poker_solver` under each row that has them. See
//! `docs/epics/EPIC-128_The_Algorithm_Bench.md`.
//!
//! One iteration of one algorithm can cost a thousand times an iteration of
//! another. `--by states` and `--by public` give each one the same work instead.
//! See `docs/epics/EPIC-141_The_Sampling_Family.md`.
//!
//! # Usage
//!
//! ```bash
//! cargo run --features full --example toy_bench -- --game kuhn --algo cfr+ --alternating
//! cargo run --features full --example toy_bench -- --game leduc --oracle
//! cargo run --features full --example toy_bench -- --game leduc --algo pcs --by public
//! ```

use clap::{Parser, ValueEnum};
use pkcore::PKError;
use pkcore::analysis::gto::solver_config::CfrVariant;
use pkcore::analysis::tabular::TabularSolver;
use pkcore::analysis::tabular::cfr::{Cfr, CfrConfig, UpdateOrder};
use pkcore::analysis::tabular::chance_sampling::ChanceSampling;
use pkcore::analysis::tabular::convergence::Convergence;
use pkcore::analysis::tabular::external_sampling::ExternalSampling;
use pkcore::analysis::tabular::fictitious_play::{FictitiousPlay, FpConfig};
use pkcore::analysis::tabular::outcome_sampling::OutcomeSampling;
use pkcore::analysis::tabular::public_chance_sampling::PublicChanceSampling;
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
    /// Monte Carlo CFR. One iteration is one sampled deal per player, so its
    /// columns do not compare with the others.
    Mccfr,
    /// Chance sampling: one deal, every action.
    Cs,
    /// Public chance sampling: one board, every hand.
    Pcs,
    /// Outcome sampling: one played hand.
    Os,
    /// Fictitious Play, in every form.
    Fp,
}

/// What the columns count.
#[derive(Clone, Copy, Debug, Eq, PartialEq, ValueEnum)]
enum By {
    Iterations,
    /// Game states entered.
    States,
    /// Public states entered, each once per walk.
    Public,
}

impl By {
    const BUDGETS: [u64; 5] = [1_000, 10_000, 100_000, 1_000_000, 10_000_000];

    fn columns(self) -> &'static [u64] {
        match self {
            By::Iterations => &Convergence::CHECKPOINTS,
            By::States => &Self::BUDGETS,
            // A full walk of Leduc is 39 states for each public one.
            By::Public => &Self::BUDGETS[..4],
        }
    }

    fn unit(self) -> &'static str {
        match self {
            By::Iterations => "iterations",
            By::States => "states visited",
            By::Public => "public states visited",
        }
    }
}

/// One row of the table.
#[derive(Clone, Debug)]
enum Entry {
    Cfr(CfrConfig),
    Mccfr { linear: bool },
    Cs,
    Pcs,
    Os,
    Fp(FpConfig),
}

impl Algo {
    fn entries(self, orders: &[UpdateOrder]) -> Vec<Entry> {
        let variant = match self {
            Algo::Cfr => CfrVariant::Vanilla,
            Algo::CfrPlus => CfrVariant::CfrPlus,
            Algo::Linear => CfrVariant::linear(),
            Algo::Dcfr => CfrVariant::default(),
            Algo::Mccfr => return [false, true].map(|linear| Entry::Mccfr { linear }).to_vec(),
            Algo::Cs => return vec![Entry::Cs],
            Algo::Pcs => return vec![Entry::Pcs],
            Algo::Os => return vec![Entry::Os],
            Algo::Fp => {
                let mut entries = vec![];
                for (linear, optimistic) in [(false, false), (true, false), (false, true), (true, true)] {
                    entries.extend(orders.iter().map(|order| {
                        Entry::Fp(FpConfig {
                            linear,
                            optimistic,
                            order: *order,
                        })
                    }));
                }
                return entries;
            }
        };
        orders
            .iter()
            .map(|order| {
                Entry::Cfr(CfrConfig {
                    variant: variant.clone(),
                    order: *order,
                })
            })
            .collect()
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
    /// What the columns count.
    #[arg(long, value_enum, default_value_t = By::Iterations)]
    by: By,
    /// Update one player at a time. The sampling algorithms always do.
    #[arg(long)]
    alternating: bool,
    /// Where the random numbers of the sampling algorithms start.
    #[arg(long, default_value_t = 7)]
    seed: u64,
    /// Print the reference solver's row under each row. It counts iterations, so
    /// it does not go with `--by`.
    #[arg(long)]
    oracle: bool,
}

struct Bench {
    entries: Vec<Entry>,
    by: By,
    seed: u64,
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
        let entries = algos.into_iter().flat_map(|algo| algo.entries(&orders)).collect();
        let oracle = if args.oracle && args.by == By::Iterations {
            Some(serde_json::from_str(ORACLE)?)
        } else {
            None
        };
        Ok(Bench {
            entries,
            by: args.by,
            seed: args.seed,
            oracle,
        })
    }

    /// `key` is the game's name in the fixture.
    fn print<G: ExtensiveGame + Clone>(&self, title: &str, key: Option<&str>, game: &G) -> Result<(), PKError> {
        println!("**{title}**");
        println!();
        let header: Vec<String> = self.by.columns().iter().map(ToString::to_string).collect();
        println!("| Algorithm | {} |", header.join(" | "));
        println!("|---|{}", "---|".repeat(header.len()));
        for entry in &self.entries {
            let game = game.clone();
            let (label, cells) = match entry {
                Entry::Cfr(config) => self.measure(Cfr::new(game, config.clone())?)?,
                Entry::Mccfr { linear } => self.measure(ExternalSampling::new(game, self.seed, *linear)?)?,
                Entry::Cs => self.measure(ChanceSampling::new(game, self.seed)?)?,
                Entry::Pcs => self.measure(PublicChanceSampling::new(game, self.seed)?)?,
                Entry::Os => self.measure(OutcomeSampling::new(
                    game,
                    self.seed,
                    OutcomeSampling::<G>::EXPLORATION,
                )?)?,
                Entry::Fp(config) => self.measure(FictitiousPlay::new(game, *config)?)?,
            };
            Self::row(&label, cells.into_iter());
            if let (Some(oracle), Some(key)) = (&self.oracle, key)
                && let Some(cells) = oracle["games"][key]["rows"][&label].as_array()
            {
                Self::row(&format!("{label}, oracle"), cells.iter().filter_map(Value::as_f64));
            }
        }
        println!();
        Ok(())
    }

    fn measure<G: ExtensiveGame, S: TabularSolver<G>>(&self, mut solver: S) -> Result<(String, Vec<f64>), PKError> {
        let columns = self.by.columns();
        let points = match self.by {
            By::Iterations => Convergence::table(&mut solver, columns),
            By::States => Convergence::at_states(&mut solver, columns),
            By::Public => Convergence::at_public_states(&mut solver, columns),
        }?;
        let cells = points.iter().map(|point| point.gap.exploitability).collect();
        Ok((solver.label(), cells))
    }

    fn row(label: &str, cells: impl Iterator<Item = f64>) {
        let cells: Vec<String> = cells.map(|cell| format!("{cell:.6}")).collect();
        println!("| {label} | {} |", cells.join(" | "));
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let bench = Bench::new(&args)?;
    println!(
        "Exploitability in chips a hand, after this many {}. Lower is better.",
        args.by.unit()
    );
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
