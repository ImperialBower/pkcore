//! pkcore's river solver beside `noambrown/poker_solver`, live.
//!
//! For each spot in `tests/fixtures/oracle/river/`, the other solver finds a
//! strategy, and pkcore scores it with its own best response. Then pkcore solves
//! the spot too. The exit code is 1 if one row does not agree. See
//! `docs/epics/EPIC-129_The_River_Oracle.md`.
//!
//! # Usage
//!
//! ```bash
//! make oracle-river    # builds the other solver, then runs this
//! make oracle-record   # the same, and writes new recordings
//! ```

use clap::Parser;
use pkcore::analysis::gto::oracle::{Agreement, OracleProfile};
use pkcore::analysis::gto::solver::Solver;
use pkcore::analysis::gto::subgame::Subgame;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

/// Compares pkcore's river solver with an outside one.
#[derive(Debug, Parser)]
struct Args {
    /// The other solver's program.
    #[arg(long, default_value = "target/oracle/river_solver_optimized")]
    bin: PathBuf,
    /// The folder with the `*.subgame.json` files.
    #[arg(long, default_value = "tests/fixtures/oracle/river")]
    spots: PathBuf,
    /// Where the other solver writes its strategies. With `--record`, each good
    /// one is then copied beside its spot.
    #[arg(long, default_value = "target/oracle")]
    out: PathBuf,
    /// Write the answers beside the spots, as the recordings that
    /// `tests/oracle_river.rs` reads.
    #[arg(long)]
    record: bool,
}

/// What the other solver printed.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Printed {
    exploitability: f64,
    iterations: u64,
}

impl Printed {
    /// Reads `... iters=5,10 Exploitability (chips): 4.1 1.3 | ...`. The last
    /// number of each list belongs to the strategy in the file.
    fn parse(stdout: &str) -> Option<Self> {
        let after = |mark: &str| stdout.split_once(mark).map(|(_, rest)| rest);
        let iterations = after("iters=")?.split_whitespace().next()?;
        let chips = after("Exploitability (chips):")?.split('|').next()?;
        Some(Printed {
            exploitability: chips.split_whitespace().last()?.parse().ok()?,
            iterations: iterations.rsplit(',').next()?.parse().ok()?,
        })
    }
}

/// One spot, solved by both.
struct Row {
    name: String,
    pot: f64,
    agreement: Agreement,
}

impl Row {
    fn score_gap(&self) -> f64 {
        (self.agreement.exploitability_theirs_by_us - self.agreement.exploitability_theirs_reported).abs()
    }

    fn value_gap(&self) -> f64 {
        (self.agreement.value_ours - self.agreement.value_theirs).abs()
    }

    /// The limits of EPIC-129: the scores within `1e-6` of the pot, the values
    /// within 0.5% of the pot.
    fn agrees(&self) -> bool {
        self.score_gap() <= 1e-6 * self.pot && self.value_gap() < 0.005 * self.pot
    }

    fn print(&self) {
        println!(
            "| {} | {} | {:.6} | {:.6} | {:.7}% | {:.3} | {:.3} | {:.3}% | {:.2} | {} |",
            self.name,
            self.pot,
            self.agreement.exploitability_theirs_reported,
            self.agreement.exploitability_theirs_by_us,
            self.score_gap() / self.pot * 100.0,
            self.agreement.value_theirs,
            self.agreement.value_ours,
            self.value_gap() / self.pot * 100.0,
            self.agreement.max_strategy_difference,
            if self.agrees() { "yes" } else { "**NO**" },
        );
    }
}

struct CrossCheck;

impl CrossCheck {
    const SUFFIX: &'static str = ".subgame.json";

    fn run(args: &Args) -> Result<bool, Box<dyn Error>> {
        let mut spots: Vec<PathBuf> = std::fs::read_dir(&args.spots)?
            .filter_map(|entry| entry.ok().map(|entry| entry.path()))
            .filter(|path| path.to_string_lossy().ends_with(Self::SUFFIX))
            .collect();
        spots.sort();
        if spots.is_empty() {
            return Err(format!("no *{} in {}", Self::SUFFIX, args.spots.display()).into());
        }

        println!("Chips a hand. Score: how much a perfect opponent wins from the oracle's strategy.");
        println!("Limits: the scores within 0.0001% of the pot, the values within 0.5%.");
        println!("Strategy gap is for information. Two good strategies can be far apart.\n");
        println!(
            "| Spot | Pot | Score, oracle | Score, pkcore | Score gap | Value, oracle | Value, pkcore | Value gap | Strategy gap | Agrees |"
        );
        println!("|---|---|---|---|---|---|---|---|---|---|");
        let mut all_agree = true;
        for spot in &spots {
            let row = Self::check(args, spot)?;
            row.print();
            all_agree &= row.agrees();
        }
        Ok(all_agree)
    }

    fn check(args: &Args, spot: &Path) -> Result<Row, Box<dyn Error>> {
        let file = spot.file_name().unwrap_or_default().to_string_lossy();
        let name = file.trim_end_matches(Self::SUFFIX).to_string();
        let subgame = Subgame::from_json_str(&std::fs::read_to_string(spot)?)?;
        #[allow(clippy::cast_precision_loss)] // small pots
        let pot = subgame.pot as f64;
        let target = pot / 1_000.0;

        std::fs::create_dir_all(&args.out)?;
        let dump = args.out.join(format!("{name}.dump.json"));
        // An old file must not pass for a new answer.
        if dump.exists() {
            std::fs::remove_file(&dump)?;
        }
        let output = Command::new(&args.bin)
            .arg("--config")
            .arg(spot)
            .args([
                "--algo",
                "dcfr",
                "--iters",
                "20000",
                "--target-exp",
                &target.to_string(),
            ])
            .arg("--dump-strategy")
            .arg(&dump)
            .output()
            .map_err(|error| format!("cannot run {}: {error}. Try `make oracle-river`.", args.bin.display()))?;
        if !output.status.success() {
            return Err(format!("{name}: {}", String::from_utf8_lossy(&output.stderr)).into());
        }
        let stdout = String::from_utf8_lossy(&output.stdout);
        let printed = Printed::parse(&stdout).ok_or_else(|| format!("{name}: cannot read {stdout}"))?;
        let theirs = OracleProfile::from_json_str(&std::fs::read_to_string(&dump)?)?;
        // Only now: a run that fails must leave the old recording.
        if args.record {
            std::fs::copy(&dump, args.spots.join(format!("{name}.dump.json")))?;
            let answer = serde_json::json!({
                "exploitability": printed.exploitability,
                "iterations": printed.iterations,
                "target": target,
            });
            let text = serde_json::to_string_pretty(&answer)? + "\n";
            std::fs::write(args.spots.join(format!("{name}.oracle.json")), text)?;
        }

        let (config, oop, ip) = subgame.to_solver_config()?;
        let mut solver = Solver::new_weighted(config.with_target_exploitability(0.005 * pot), oop, ip)?;
        solver.solve();
        let agreement = solver.agreement(&theirs, printed.exploitability)?;
        Ok(Row { name, pot, agreement })
    }
}

fn main() -> ExitCode {
    match CrossCheck::run(&Args::parse()) {
        Ok(true) => {
            println!("\nThe two solvers agree on every spot.");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("\nThe two solvers do not agree. One of them is wrong.");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
