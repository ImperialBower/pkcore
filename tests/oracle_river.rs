//! pkcore's river solver against `noambrown/poker_solver`, on seven recorded
//! spots. The other solver is not needed: its answers are in
//! `tests/fixtures/oracle/river/`. See the README there, and
//! `docs/epics/EPIC-129_The_River_Oracle.md`.
//!
//! If a test here fails, do not loosen it. One of the two solvers is wrong.

use pkcore::analysis::gto::oracle::{Agreement, OracleProfile};
use pkcore::analysis::gto::river_solver::RiverSolver;
use pkcore::analysis::gto::solver::Solver;
use pkcore::analysis::gto::subgame::Subgame;
use serde_json::Value;

struct Spot {
    subgame: &'static str,
    dump: &'static str,
    oracle: &'static str,
}

macro_rules! spot {
    ($name:literal) => {
        Spot {
            subgame: include_str!(concat!("fixtures/oracle/river/", $name, ".subgame.json")),
            dump: include_str!(concat!("fixtures/oracle/river/", $name, ".dump.json")),
            oracle: include_str!(concat!("fixtures/oracle/river/", $name, ".oracle.json")),
        }
    };
}

impl Spot {
    /// Solves the spot to 0.5% of the pot with both of pkcore's solvers, and
    /// checks them against the recording.
    fn check(&self) -> Agreement {
        let (config, oop, ip) = Subgame::from_json_str(self.subgame)
            .unwrap()
            .to_solver_config()
            .unwrap();
        #[allow(clippy::cast_precision_loss)] // small pots
        let pot = config.pot as f64;
        let half_percent = pot * 0.005;
        let config = config.with_target_exploitability(half_percent);
        let mut fast = RiverSolver::new(config.clone(), oop.clone(), ip.clone()).unwrap();
        let mut solver = Solver::new_weighted(config, oop, ip).unwrap();
        let result = solver.solve();

        let recorded: Value = serde_json::from_str(self.oracle).unwrap();
        let reported = recorded["exploitability"].as_f64().unwrap();
        let theirs = OracleProfile::from_json_str(self.dump).unwrap();
        let agreement = solver.agreement(&theirs, reported).unwrap();
        println!("{} iterations, {agreement:?}", result.iterations);

        let gap = (agreement.exploitability_theirs_by_us - reported).abs();
        assert!(gap <= 1e-6 * pot, "the best responses differ by {gap}: {agreement:?}");
        assert!(agreement.exploitability_ours <= half_percent, "{agreement:?}");
        let gap = (agreement.value_ours - agreement.value_theirs).abs();
        assert!(gap < half_percent, "the game values differ by {gap}: {agreement:?}");

        // The fast solver, scored by the other one.
        let result = fast.solve();
        let score = solver.compare(&result.equilibrium, &theirs, reported).unwrap();
        println!("fast: {} iterations, {score:?}", result.iterations);
        assert!(score.exploitability_ours <= half_percent, "{score:?}");
        assert!((score.exploitability_ours - result.exploitability).abs() < 1e-9 * pot);
        let gap = (score.value_ours - score.value_theirs).abs();
        assert!(gap < half_percent, "the fast game value differs by {gap}: {score:?}");
        agreement
    }
}

#[test]
fn a_dry_board_with_twelve_hands_agrees() {
    spot!("1_dry_12_hands").check();
}

/// The value of this spot is known: 50 chips.
#[test]
fn the_polarised_river_agrees() {
    let agreement = spot!("2_polarised").check();
    assert!((agreement.value_ours - 50.0).abs() < 1.0, "{agreement:?}");
    assert!((agreement.value_theirs - 50.0).abs() < 1.0, "{agreement:?}");
}

#[test]
fn a_wet_board_with_forty_hands_agrees() {
    spot!("3_wet_uniform").check();
}

#[test]
fn weighted_ranges_agree() {
    spot!("4_wet_weighted").check();
}

#[test]
fn an_all_in_size_agrees() {
    spot!("5_wet_all_in").check();
}

/// One bet and one raise.
#[test]
fn one_raise_agrees() {
    let spot = spot!("6_wet_one_raise");
    assert_eq!(Subgame::from_json_str(spot.subgame).unwrap().max_raises, 2);
    // The raise matters: the other solver uses it often with some hand.
    let theirs = OracleProfile::from_json_str(spot.dump).unwrap();
    let node = &theirs.players[1].profile["b500"];
    let raise = node.actions.iter().position(|action| action == "r1000").unwrap();
    assert!(node.strategy.iter().any(|row| row[raise] > 0.5));
    spot.check();
}

/// One bet and three raises.
#[test]
fn three_raises_agree() {
    let spot = spot!("7_wet_three_raises");
    assert_eq!(Subgame::from_json_str(spot.subgame).unwrap().max_raises, 4);
    // The other solver makes the third raise with some hand.
    let theirs = OracleProfile::from_json_str(spot.dump).unwrap();
    let node = &theirs.players[1].profile["b500/r1000/r2000"];
    let raise = node.actions.iter().position(|action| action == "r4000").unwrap();
    assert!(node.strategy.iter().any(|row| row[raise] > 0.1));
    let last = &theirs.players[0].profile["b500/r1000/r2000/r4000"];
    assert_eq!(last.actions, ["c", "f"]);
    spot.check();
}

/// Proof that the check can fail: the same strategy, scored with every weight at
/// 1, does not give the recorded number.
#[test]
fn wrong_weights_do_not_agree() {
    let spot = spot!("4_wet_weighted");
    let mut subgame = Subgame::from_json_str(spot.subgame).unwrap();
    for player in &mut subgame.players {
        player.weights.fill(1.0);
    }
    let (config, oop, ip) = subgame.to_solver_config().unwrap();
    let solver = Solver::new_weighted(config, oop, ip).unwrap();
    let recorded: Value = serde_json::from_str(spot.oracle).unwrap();
    let theirs = OracleProfile::from_json_str(spot.dump).unwrap();
    let score = solver.score(&solver.import_profile(&theirs).unwrap()).unwrap();
    assert!((score.exploitability - recorded["exploitability"].as_f64().unwrap()).abs() > 1.0);
}
