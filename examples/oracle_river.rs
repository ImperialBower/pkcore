//! pkcore's river solver beside `noambrown/poker_solver`, live.
//!
//! For each spot in `tests/fixtures/oracle/river/`, the other solver finds a
//! strategy, and pkcore scores it with its own best response. Then pkcore solves
//! the spot too, with its pair solver and with its fast solver. The exit code is 1 if one row does not agree. See
//! `docs/epics/EPIC-129_The_River_Oracle.md`.
//!
//! The time cells are the seconds each solver iterates to get to 0.5% of the
//! pot. Set-up and exploitability checks are not in them.
//!
//! # Usage
//!
//! ```bash
//! make oracle-river    # builds the other solver, then runs this
//! make oracle-record   # the same, and writes new recordings
//! ```

use clap::Parser;
use pkcore::analysis::gto::oracle::{Agreement, OracleProfile};
use pkcore::analysis::gto::river_solver::RiverSolver;
use pkcore::analysis::gto::solver::Solver;
use pkcore::analysis::gto::subgame::Subgame;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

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

/// Seconds of iterations to 0.5% of the pot.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Seconds {
    pkcore: f64,
    fast: f64,
    oracle: f64,
}

/// One spot, solved by both.
struct Row {
    name: String,
    pot: f64,
    seconds: Seconds,
    agreement: Agreement,
    /// The fast solver's strategy, scored by the pair solver.
    fast: Agreement,
}

impl Row {
    fn score_gap(&self) -> f64 {
        (self.agreement.exploitability_theirs_by_us - self.agreement.exploitability_theirs_reported).abs()
    }

    fn value_gap(agreement: &Agreement) -> f64 {
        (agreement.value_ours - agreement.value_theirs).abs()
    }

    /// The limits of EPIC-129: the scores within `1e-6` of the pot, the values
    /// within 0.5% of the pot. Both pkcore solvers must also be that good.
    fn agrees(&self) -> bool {
        let limit = 0.005 * self.pot;
        self.score_gap() <= 1e-6 * self.pot
            && [self.agreement, self.fast]
                .iter()
                .all(|agreement| Self::value_gap(agreement) < limit && agreement.exploitability_ours <= limit)
    }

    fn print(&self) {
        println!(
            "| {} | {} | {:.6} | {:.6} | {:.7}% | {:.3} | {:.3} | {:.3}% | {:.3} | {:.3}% | {:.2} | {:.6} | {:.6} | {:.6} | {:.1} | {} |",
            self.name,
            self.pot,
            self.agreement.exploitability_theirs_reported,
            self.agreement.exploitability_theirs_by_us,
            self.score_gap() / self.pot * 100.0,
            self.agreement.value_theirs,
            self.agreement.value_ours,
            Self::value_gap(&self.agreement) / self.pot * 100.0,
            self.fast.value_ours,
            Self::value_gap(&self.fast) / self.pot * 100.0,
            self.agreement.max_strategy_difference,
            self.seconds.pkcore,
            self.seconds.fast,
            self.seconds.oracle,
            self.seconds.fast / self.seconds.oracle,
            if self.agrees() { "yes" } else { "**NO**" },
        );
    }
}

struct CrossCheck;

impl CrossCheck {
    const SUFFIX: &'static str = ".subgame.json";
    /// The target of the timed solves, as a part of the pot.
    const TIMED_TARGET: f64 = 0.005;
    /// The oracle prints its time in whole milliseconds, and it solves a spot in
    /// less than one. So one iteration is timed over this many.
    const TIMED_ITERATIONS: u32 = 100_000;
    const TIMED_SOLVES: u32 = 1_000;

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
        println!("Fast: pkcore's solver that walks the tree once for a whole range.");
        println!("Strategy gap is for information. Two good strategies can be far apart.");
        println!("Seconds: the iterations to get to 0.5% of the pot, without set-up and checks.\n");
        println!(
            "| Spot | Pot | Score, oracle | Score, pkcore | Score gap | Value, oracle | Value, pkcore | Value gap | Value, fast | Value gap, fast | Strategy gap | Seconds, pkcore | Seconds, fast | Seconds, oracle | Fast / oracle | Agrees |"
        );
        println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|");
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
        let dump_arg = dump.to_string_lossy();
        let target_arg = target.to_string();
        let stdout = Self::oracle(
            args,
            spot,
            &[
                "--iters",
                "20000",
                "--target-exp",
                &target_arg,
                "--dump-strategy",
                &dump_arg,
            ],
        )?;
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
        let config = config.with_target_exploitability(Self::TIMED_TARGET * pot);
        let mut solver = Solver::new_weighted(config.clone(), oop.clone(), ip.clone())?;
        let result = solver.solve();
        if result.exploitability > Self::TIMED_TARGET * pot {
            return Err(format!("{name}: pkcore did not get to 0.5% of the pot").into());
        }
        let agreement = solver.agreement(&theirs, printed.exploitability)?;
        let fast_solver = RiverSolver::new(config.clone(), oop.clone(), ip.clone())?;
        let fast_result = fast_solver.clone().solve();
        let fast = solver.compare(&fast_result.equilibrium, &theirs, printed.exploitability)?;
        let seconds = Seconds {
            pkcore: Self::time_pkcore(Solver::new_weighted(config, oop, ip)?, result.iterations),
            fast: Self::time_fast(&fast_solver, fast_result.iterations),
            oracle: Self::time_oracle(args, spot, pot)?,
        };
        Ok(Row {
            name,
            pot,
            seconds,
            agreement,
            fast,
        })
    }

    /// Runs the other solver on a spot, and gives what it printed.
    fn oracle(args: &Args, spot: &Path, options: &[&str]) -> Result<String, Box<dyn Error>> {
        let output = Command::new(&args.bin)
            .arg("--config")
            .arg(spot)
            .args(["--algo", "dcfr"])
            .args(options)
            .output()
            .map_err(|error| format!("cannot run {}: {error}. Try `make oracle-river`.", args.bin.display()))?;
        if !output.status.success() {
            return Err(format!("{}: {}", spot.display(), String::from_utf8_lossy(&output.stderr)).into());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Seconds for a new solver to do as many iterations as the solve needed.
    fn time_pkcore(mut solver: Solver, iterations: usize) -> f64 {
        let start = Instant::now();
        for _ in 0..iterations {
            solver.iterate();
        }
        start.elapsed().as_secs_f64()
    }

    /// As `time_pkcore`, but the mean of many new solvers: one is done in much
    /// less than a millisecond.
    fn time_fast(solver: &RiverSolver, iterations: usize) -> f64 {
        let mut total = 0.0;
        for _ in 0..Self::TIMED_SOLVES {
            let mut solver = solver.clone();
            let start = Instant::now();
            for _ in 0..iterations {
                solver.iterate();
            }
            total += start.elapsed().as_secs_f64();
        }
        total / f64::from(Self::TIMED_SOLVES)
    }

    /// The iterations the other solver needs, times its seconds for one.
    fn time_oracle(args: &Args, spot: &Path, pot: f64) -> Result<f64, Box<dyn Error>> {
        let target = Self::TIMED_TARGET * pot;
        let stdout = Self::oracle(args, spot, &["--iters", "20000", "--target-exp", &target.to_string()])?;
        let printed = Printed::parse(&stdout).ok_or_else(|| format!("{}: cannot read {stdout}", spot.display()))?;
        if printed.exploitability > target {
            return Err(format!("{}: the oracle did not get to 0.5% of the pot", spot.display()).into());
        }
        let stdout = Self::oracle(
            args,
            spot,
            &["--iters", &Self::TIMED_ITERATIONS.to_string(), "--no-eval"],
        )?;
        let total: f64 = stdout
            .split_once("time_sec=")
            .and_then(|(_, rest)| rest.split(')').next()?.trim().parse().ok())
            .ok_or_else(|| format!("{}: no time in {stdout}", spot.display()))?;
        #[allow(clippy::cast_precision_loss)] // at most 20,000
        let iterations = printed.iterations as f64;
        Ok(total / f64::from(Self::TIMED_ITERATIONS) * iterations)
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
