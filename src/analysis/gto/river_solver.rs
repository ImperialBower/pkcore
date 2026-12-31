//! A fast river solver: one walk of the tree for a whole range.
//!
//! [`Solver`] walks the tree once for each
//! pair of hands. [`RiverSolver`] walks it once for each player. At each node it
//! holds one number for each hand: how likely the other player is to get there
//! with it (Johanson et al. 2011). A showdown is then two passes over the hands,
//! from weak to strong, and not a loop over pairs.
//!
//! The two solvers play the same game on the same tree. So `Solver::score` can
//! score a strategy of this one. The strategies are not the same number for
//! number: this one updates one player, then the other.
//!
//! See `docs/epics/EPIC-131_Vectorised_Engine.md`.

use crate::analysis::gto::game_tree::{GameTree, Node, NodeId, Player, TerminalOutcome};
use crate::analysis::gto::solver::{Discounts, Solver, SolverError, SolverResult, WeightedHands};
use crate::analysis::gto::solver_config::{CfrVariant, SolverConfig};
use crate::analysis::gto::strategy_profile::{ActionFrequencies, StrategyProfile};
use crate::arrays::HandRanker;
use crate::arrays::seven::Seven;
use crate::arrays::two::Two;
use crate::card::Card;
use crate::play::board::Board;
use std::collections::HashMap;

/// One player's hands, from weak to strong. Each list has one entry for each.
#[derive(Clone, Debug)]
struct Seat {
    hands: Vec<Two>,
    weights: Vec<f64>,
    /// The two hole cards, as places in a list of all the hole cards.
    cards: Vec<[usize; 2]>,
    /// Where the other player has the same hand.
    same: Vec<Option<usize>>,
    /// How many of the other player's hands are weaker.
    weaker: Vec<usize>,
    /// Where the other player's stronger hands start.
    stronger: Vec<usize>,
}

/// A node of the tree. Seat 0 is out of position.
#[derive(Clone, Copy, Debug)]
enum Spot {
    Action {
        seat: usize,
        actions: usize,
        /// Where its children start in `RiverSolver::children`.
        first_child: usize,
        /// Where its numbers start in `regrets` and `strategy_sum`: all hands
        /// for the first action, then all hands for the next.
        table: usize,
    },
    Fold {
        winner: usize,
        half_pot: f64,
    },
    Showdown {
        half_pot: f64,
    },
}

/// Drives CFR over a river tree, with a whole range in each walk.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - no hand shares a card with the board
///
/// # Examples
///
/// ```
/// use pkcore::analysis::gto::combos::Combos;
/// use pkcore::analysis::gto::river_solver::RiverSolver;
/// use pkcore::analysis::gto::solver::WeightedHands;
/// use pkcore::analysis::gto::solver_config::SolverConfig;
/// use pkcore::arrays::two::Two;
/// use pkcore::play::board::Board;
/// use std::str::FromStr;
///
/// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
/// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
/// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0), (Two::HAND_QS_QH, 1.0)]).unwrap();
/// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
/// let mut solver = RiverSolver::new(config, oop, ip).unwrap();
/// let result = solver.solve();
/// assert!(result.exploitability < 1.0);
/// ```
#[derive(Clone, Debug)]
pub struct RiverSolver {
    config: SolverConfig,
    seats: [Seat; 2],
    /// In the order of the `GameTree`, so a place here is a `NodeId`.
    spots: Vec<Spot>,
    children: Vec<usize>,
    root: usize,
    regrets: Vec<f64>,
    strategy_sum: Vec<f64>,
    /// Working space for one walk.
    scratch: Vec<f64>,
    /// The summed weight of every pair of hands that can be dealt.
    total_weight: f64,
    iteration: usize,
}

impl RiverSolver {
    /// The cards in a deck.
    const CARDS: usize = 52;

    /// A solver for the river spot in `config`.
    ///
    /// The hands come from `oop` and `ip`. `config.hero_range` and
    /// `config.villain_range` are not read. For a range without weights, use
    /// [`WeightedHands::uniform`].
    ///
    /// # Errors
    ///
    /// [`SolverError::Range`] if the board does not have five cards, if a hand
    /// touches it, or if no hand of one player can be dealt together with a hand
    /// of the other.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let aces = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// // Both players cannot have the same two aces.
    /// assert!(RiverSolver::new(config, aces.clone(), aces).is_err());
    /// ```
    pub fn new(config: SolverConfig, oop: WeightedHands, ip: WeightedHands) -> Result<Self, SolverError> {
        let (oop, ip) = Solver::playable_ranges(&config.board, oop, ip)?;
        let seats = Self::seats(&config.board, &oop.scaled(), &ip.scaled())?;
        let total_weight = Self::total_weight(&seats)?;
        let tree = GameTree::build_river(&config);
        let mut solver = RiverSolver {
            config,
            seats,
            spots: Vec::with_capacity(tree.len()),
            children: vec![],
            root: tree.root_id().as_usize(),
            regrets: vec![],
            strategy_sum: vec![],
            scratch: vec![],
            total_weight,
            iteration: 0,
        };
        solver.add_tree(&tree)?;
        solver.scratch = vec![0.0; solver.scratch_size(solver.root)];
        Ok(solver)
    }

    /// Runs one iteration: a walk that updates the player out of position, then
    /// one that updates the player in position.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// let mut solver = RiverSolver::new(config, oop, ip).unwrap();
    /// solver.iterate();
    /// assert_eq!(solver.iteration(), 1);
    /// ```
    pub fn iterate(&mut self) {
        self.iteration += 1;
        let discounts = Discounts::for_iteration(&self.config.cfr_variant, self.iteration);
        let mut scratch = std::mem::take(&mut self.scratch);
        for seat in 0..2 {
            let reach = self.seats[1 - seat].weights.clone();
            let (values, rest) = scratch.split_at_mut(self.seats[seat].hands.len());
            self.train(self.root, seat, &discounts, &reach, values, rest);
        }
        self.scratch = scratch;
    }

    /// How many iterations are done.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// assert_eq!(RiverSolver::new(config, oop, ip).unwrap().iteration(), 0);
    /// ```
    #[must_use]
    pub fn iteration(&self) -> usize {
        self.iteration
    }

    /// Runs until the target is met, or for `config.max_iterations` iterations.
    /// The rules are those of [`Solver::solve`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200)
    ///     .with_max_iterations(10)
    ///     .with_target_exploitability(0.0);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// let mut solver = RiverSolver::new(config, oop, ip).unwrap();
    /// assert_eq!(solver.solve().iterations, 10);
    /// ```
    pub fn solve(&mut self) -> SolverResult {
        let target = self.config.target_exploitability;
        let check_every = self.config.check_every.max(1);
        for done in 1..=self.config.max_iterations {
            self.iterate();
            if target > 0.0 && done % check_every == 0 && self.exploitability() <= target {
                break;
            }
        }
        SolverResult {
            iterations: self.iteration,
            exploitability: self.exploitability(),
            equilibrium: self.equilibrium(),
        }
    }

    /// How far the average strategy is from equilibrium, in chips per hand. The
    /// meaning is that of [`Solver::compute_exploitability`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::WeightedHands;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// // Before the first iteration each player plays at random.
    /// assert!(RiverSolver::new(config, oop, ip).unwrap().exploitability() > 1.0);
    /// ```
    #[must_use]
    pub fn exploitability(&self) -> f64 {
        let mut scratch = vec![0.0; self.scratch.len()];
        let gains: f64 = (0..2)
            .map(|seat| {
                let me = &self.seats[seat];
                let (values, rest) = scratch.split_at_mut(me.hands.len());
                self.best_response(self.root, seat, &self.seats[1 - seat].weights, values, rest);
                me.weights
                    .iter()
                    .zip(values.iter())
                    .map(|(weight, value)| weight * value)
                    .sum::<f64>()
            })
            .sum();
        gains / self.total_weight / 2.0
    }

    /// The average strategy so far. Its nodes are those of
    /// [`GameTree::build_river`], as for [`Solver::equilibrium`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::river_solver::RiverSolver;
    /// use pkcore::analysis::gto::solver::{Solver, WeightedHands};
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::arrays::two::Two;
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// let board = Board::from_str("Jd 8c 5h 3s 2d").unwrap();
    /// let config = SolverConfig::new(Combos::default(), Combos::default(), board, 1_000, 200);
    /// let oop = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
    /// let ip = WeightedHands::new(vec![(Two::HAND_KS_KH, 1.0)]).unwrap();
    /// let mut fast = RiverSolver::new(config.clone(), oop.clone(), ip.clone()).unwrap();
    /// fast.iterate();
    /// let slow = Solver::new_weighted(config, oop, ip).unwrap();
    /// assert!(slow.score(&fast.equilibrium()).is_ok());
    /// ```
    #[must_use]
    pub fn equilibrium(&self) -> StrategyProfile {
        let mut map = HashMap::new();
        for (index, spot) in self.spots.iter().enumerate() {
            let Spot::Action {
                seat, actions, table, ..
            } = *spot
            else {
                continue;
            };
            let hands = &self.seats[seat].hands;
            let mut strategy = vec![0.0; actions * hands.len()];
            let mut totals = vec![0.0; hands.len()];
            Self::to_strategy(&self.strategy_sum[table..], &mut strategy, &mut totals);
            let rows = hands
                .iter()
                .enumerate()
                .map(|(place, hand)| {
                    let freqs = strategy.iter().skip(place).step_by(hands.len()).copied().collect();
                    (*hand, ActionFrequencies::from_normalized(freqs))
                })
                .collect();
            map.insert(NodeId::new(index), rows);
        }
        StrategyProfile::from_map(map)
    }

    // region Set-up

    fn seats(board: &Board, oop: &WeightedHands, ip: &WeightedHands) -> Result<[Seat; 2], SolverError> {
        let ranked = [Self::ranked(board, oop)?, Self::ranked(board, ip)?];
        let mut deck: Vec<Card> = ranked.iter().flatten().flat_map(|(_, hand, _)| hand.to_arr()).collect();
        deck.sort_unstable();
        deck.dedup();
        let place = |card: Card| deck.binary_search(&card).unwrap_or_default();
        let seat = |me: usize| {
            let (mine, theirs) = (&ranked[me], &ranked[1 - me]);
            Seat {
                hands: mine.iter().map(|(_, hand, _)| *hand).collect(),
                weights: mine.iter().map(|(_, _, weight)| *weight).collect(),
                cards: mine.iter().map(|(_, hand, _)| hand.to_arr().map(place)).collect(),
                same: mine
                    .iter()
                    .map(|(_, hand, _)| theirs.iter().position(|(_, other, _)| other == hand))
                    .collect(),
                // A low rank is a strong hand.
                weaker: mine
                    .iter()
                    .map(|(rank, _, _)| theirs.partition_point(|(other, _, _)| other > rank))
                    .collect(),
                stronger: mine
                    .iter()
                    .map(|(rank, _, _)| theirs.partition_point(|(other, _, _)| other >= rank))
                    .collect(),
            }
        };
        Ok([seat(0), seat(1)])
    }

    /// The hands with their rank and weight, from weak to strong.
    fn ranked(board: &Board, range: &WeightedHands) -> Result<Vec<(u16, Two, f64)>, SolverError> {
        let mut ranked = range
            .as_slice()
            .iter()
            .map(
                |(hand, weight)| match Seven::from_case_and_board(hand, board).hand_rank_value() {
                    0 => Err(SolverError::Range(format!("{hand} has no rank on the board {board}"))),
                    rank => Ok((rank, *hand, *weight)),
                },
            )
            .collect::<Result<Vec<_>, SolverError>>()?;
        ranked.sort_by_key(|(rank, _, _)| std::cmp::Reverse(*rank));
        Ok(ranked)
    }

    fn total_weight(seats: &[Seat; 2]) -> Result<f64, SolverError> {
        let [oop, ip] = seats;
        let mut total = 0.0;
        for (cards, weight) in oop.cards.iter().zip(&oop.weights) {
            for (others, other_weight) in ip.cards.iter().zip(&ip.weights) {
                if !cards.iter().any(|card| others.contains(card)) {
                    total += weight * other_weight;
                }
            }
        }
        if total > 0.0 {
            Ok(total)
        } else {
            Err(SolverError::Range(
                "no two hands can be dealt together, or they have too little weight".to_string(),
            ))
        }
    }

    fn add_tree(&mut self, tree: &GameTree) -> Result<(), SolverError> {
        let seat_of = |player: Player| usize::from(player == Player::Ip);
        let mut table = 0;
        for index in 0..tree.len() {
            let spot = match tree.get(NodeId::new(index)) {
                Some(Node::Action(node)) => {
                    let seat = seat_of(node.player);
                    let actions = node.children.len();
                    let spot = Spot::Action {
                        seat,
                        actions,
                        first_child: self.children.len(),
                        table,
                    };
                    self.children.extend(node.children.iter().map(|child| child.as_usize()));
                    table += actions * self.seats[seat].hands.len();
                    spot
                }
                Some(Node::Terminal(node)) => {
                    #[allow(clippy::cast_precision_loss)] // chips, far below 2^52
                    let half_pot = node.pot as f64 / 2.0;
                    match node.outcome {
                        TerminalOutcome::Fold { winner } => Spot::Fold {
                            winner: seat_of(winner),
                            half_pot,
                        },
                        TerminalOutcome::Showdown => Spot::Showdown { half_pot },
                    }
                }
                Some(Node::Chance(_)) | None => {
                    return Err(SolverError::Profile("this solver is for the river only".to_string()));
                }
            };
            self.spots.push(spot);
        }
        self.regrets = vec![0.0; table];
        self.strategy_sum = vec![0.0; table];
        Ok(())
    }

    /// The working space that a walk from `node` needs, with its own values.
    fn scratch_size(&self, node: usize) -> usize {
        let hands = self.seats[0].hands.len().max(self.seats[1].hands.len());
        match self.spots[node] {
            Spot::Action {
                actions, first_child, ..
            } => {
                let below = self.children[first_child..first_child + actions]
                    .iter()
                    .map(|child| self.scratch_size(*child))
                    .max()
                    .unwrap_or_default();
                (2 * actions + 2) * hands + below
            }
            Spot::Fold { .. } | Spot::Showdown { .. } => hands,
        }
    }

    // endregion

    // region Walks

    /// One CFR walk for `me`. `reach` has one number for each hand of the other
    /// player: its weight, times the chance that it plays to `node`. `values`
    /// gets what each of my hands wins, times that reach.
    fn train(
        &mut self,
        node: usize,
        me: usize,
        discounts: &Discounts,
        reach: &[f64],
        values: &mut [f64],
        scratch: &mut [f64],
    ) {
        let Spot::Action {
            seat,
            actions,
            first_child,
            table,
        } = self.spots[node]
        else {
            self.payoff(self.spots[node], me, reach, values);
            return;
        };
        let hands = self.seats[seat].hands.len();
        let cells = table..table + actions * hands;
        let (strategy, scratch) = scratch.split_at_mut(actions * hands);
        let (totals, scratch) = scratch.split_at_mut(hands);
        Self::to_strategy(&self.regrets[cells.clone()], strategy, totals);
        values.fill(0.0);

        if seat == me {
            let (action_values, scratch) = scratch.split_at_mut(actions * hands);
            for (action, (mine, chances)) in action_values
                .chunks_exact_mut(hands)
                .zip(strategy.chunks_exact(hands))
                .enumerate()
            {
                self.train(self.children[first_child + action], me, discounts, reach, mine, scratch);
                for ((value, one), chance) in values.iter_mut().zip(mine.iter()).zip(chances) {
                    *value += one * chance;
                }
            }
            let floor = if self.config.cfr_variant == CfrVariant::CfrPlus {
                0.0
            } else {
                f64::NEG_INFINITY
            };
            let (positive, negative) = (discounts.positive_regret, discounts.negative_regret);
            for (regrets, mine) in self.regrets[cells]
                .chunks_exact_mut(hands)
                .zip(action_values.chunks_exact(hands))
            {
                for ((regret, one), value) in regrets.iter_mut().zip(mine).zip(values.iter()) {
                    let factor = if *regret > 0.0 { positive } else { negative };
                    *regret = (*regret * factor + (one - value)).max(floor);
                }
            }
        } else {
            // This walk has the other player's reach, so it adds to that
            // player's average strategy.
            let (next_reach, scratch) = scratch.split_at_mut(hands);
            for (action, chances) in strategy.chunks_exact(hands).enumerate() {
                let sums = &mut self.strategy_sum[table + action * hands..][..hands];
                for (((next, sum), chance), before) in next_reach.iter_mut().zip(sums).zip(chances).zip(reach) {
                    *next = before * chance;
                    *sum = *sum * discounts.strategy_sum + discounts.strategy_weight * *next;
                }
                let child = self.children[first_child + action];
                let (child_values, scratch) = scratch.split_at_mut(values.len());
                self.train(child, me, discounts, next_reach, child_values, scratch);
                for (value, one) in values.iter_mut().zip(child_values.iter()) {
                    *value += one;
                }
            }
        }
    }

    /// As [`RiverSolver::train`], but I take my best action with each hand, and
    /// the other player plays the average strategy. It changes no regret.
    fn best_response(&self, node: usize, me: usize, reach: &[f64], values: &mut [f64], scratch: &mut [f64]) {
        let Spot::Action {
            seat,
            actions,
            first_child,
            table,
        } = self.spots[node]
        else {
            self.payoff(self.spots[node], me, reach, values);
            return;
        };
        let children = &self.children[first_child..first_child + actions];
        if seat == me {
            values.fill(f64::NEG_INFINITY);
            for child in children {
                let (child_values, scratch) = scratch.split_at_mut(values.len());
                self.best_response(*child, me, reach, child_values, scratch);
                for (value, one) in values.iter_mut().zip(child_values.iter()) {
                    *value = value.max(*one);
                }
            }
        } else {
            let hands = reach.len();
            let (strategy, scratch) = scratch.split_at_mut(actions * hands);
            let (next_reach, scratch) = scratch.split_at_mut(hands);
            Self::to_strategy(&self.strategy_sum[table..], strategy, next_reach);
            values.fill(0.0);
            for (child, chances) in children.iter().zip(strategy.chunks_exact(hands)) {
                for ((next, chance), before) in next_reach.iter_mut().zip(chances).zip(reach) {
                    *next = before * chance;
                }
                let (child_values, scratch) = scratch.split_at_mut(values.len());
                self.best_response(*child, me, next_reach, child_values, scratch);
                for (value, one) in values.iter_mut().zip(child_values.iter()) {
                    *value += one;
                }
            }
        }
    }

    /// The share that each action has of the positive numbers in `table`. With
    /// no positive number, each action gets the same share.
    fn to_strategy(table: &[f64], strategy: &mut [f64], totals: &mut [f64]) {
        let hands = totals.len();
        totals.fill(0.0);
        for (row, cells) in strategy.chunks_exact_mut(hands).zip(table.chunks_exact(hands)) {
            for ((share, cell), total) in row.iter_mut().zip(cells).zip(totals.iter_mut()) {
                *share = cell.max(0.0);
                *total += *share;
            }
        }
        #[allow(clippy::cast_precision_loss)] // a few actions
        let equal = 1.0 / (strategy.len() / hands) as f64;
        for row in strategy.chunks_exact_mut(hands) {
            for (share, total) in row.iter_mut().zip(totals.iter()) {
                *share = if *total > 0.0 { *share / total } else { equal };
            }
        }
    }

    // endregion

    // region Ends of the hand

    /// What each of my hands wins at the end of the hand, summed over the other
    /// player's hands that share no card with it.
    fn payoff(&self, spot: Spot, me: usize, reach: &[f64], values: &mut [f64]) {
        let (mine, theirs) = (&self.seats[me], &self.seats[1 - me]);
        match spot {
            Spot::Fold { winner, half_pot } => {
                let chips = if winner == me { half_pot } else { -half_pot };
                Self::fold(mine, theirs, chips, reach, values);
            }
            Spot::Showdown { half_pot } => Self::showdown(mine, theirs, half_pot, reach, values),
            Spot::Action { .. } => {}
        }
    }

    fn fold(mine: &Seat, theirs: &Seat, chips: f64, reach: &[f64], values: &mut [f64]) {
        let mut total = 0.0;
        let mut by_card = [0.0; Self::CARDS];
        for ([one, two], chance) in theirs.cards.iter().zip(reach) {
            total += chance;
            by_card[*one] += chance;
            by_card[*two] += chance;
        }
        for ((value, [one, two]), same) in values.iter_mut().zip(&mine.cards).zip(&mine.same) {
            // The same hand is in both card sums, so it was taken away twice.
            let twice = same.map_or(0.0, |place| reach[place]);
            *value = chips * (total - by_card[*one] - by_card[*two] + twice);
        }
    }

    /// Two passes: from weak to strong for the hands I beat, then back for the
    /// hands that beat me. A tie wins nothing.
    fn showdown(mine: &Seat, theirs: &Seat, half_pot: f64, reach: &[f64], values: &mut [f64]) {
        let mut total = 0.0;
        let mut by_card = [0.0; Self::CARDS];
        let mut next = 0;
        for ((value, [one, two]), weaker) in values.iter_mut().zip(&mine.cards).zip(&mine.weaker) {
            for ([first, second], chance) in theirs.cards[next..*weaker].iter().zip(&reach[next..*weaker]) {
                total += chance;
                by_card[*first] += chance;
                by_card[*second] += chance;
            }
            next = *weaker;
            *value = half_pot * (total - by_card[*one] - by_card[*two]);
        }
        total = 0.0;
        by_card.fill(0.0);
        next = reach.len();
        for ((value, [one, two]), stronger) in values.iter_mut().zip(&mine.cards).zip(&mine.stronger).rev() {
            for ([first, second], chance) in theirs.cards[*stronger..next].iter().zip(&reach[*stronger..next]) {
                total += chance;
                by_card[*first] += chance;
                by_card[*second] += chance;
            }
            next = *stronger;
            *value -= half_pot * (total - by_card[*one] - by_card[*two]);
        }
    }

    // endregion
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__gto__river_solver_tests {
    use super::*;
    use crate::analysis::gto::combos::Combos;
    use crate::analysis::gto::solver_config::{BetSize, BetSizings};
    use std::str::FromStr;

    struct Fixture;

    impl Fixture {
        fn config(board: &str) -> SolverConfig {
            SolverConfig::new(
                Combos::default(),
                Combos::default(),
                Board::from_str(board).unwrap(),
                1_000,
                200,
            )
            .with_bet_sizings(BetSizings::uniform(vec![BetSize::pot()]))
        }

        fn hands(parts: &[(&str, f64)], board: &str) -> WeightedHands {
            let board = Solver::board_cards(&Board::from_str(board).unwrap());
            let hands = parts
                .iter()
                .flat_map(|(range, weight)| {
                    WeightedHands::uniform(&Combos::from_str(range).unwrap(), &board)
                        .as_slice()
                        .iter()
                        .map(|(hand, _)| (*hand, *weight))
                        .collect::<Vec<_>>()
                })
                .collect();
            WeightedHands::new(hands).unwrap()
        }

        const WET: &'static str = "Jh Th 8c 7h 2s";

        /// Ranges with the same hands, shared cards, ties and weights.
        fn wet() -> (SolverConfig, WeightedHands, WeightedHands) {
            let config = Self::config(Self::WET).with_bet_sizings(
                BetSizings::uniform(vec![BetSize::half_pot(), BetSize::pot()])
                    .with_all_in(true)
                    .with_max_raises(3),
            );
            let oop = Self::hands(&[("AJs", 1.0), ("99,A9s", 0.5), ("KQo", 0.3)], Self::WET);
            let ip = Self::hands(&[("AJs,AJo", 0.7), ("KQo", 1.0), ("99,22", 0.2)], Self::WET);
            (config, oop, ip)
        }
    }

    /// The value for the pot-size bet is known: 50 chips.
    #[test]
    fn the_polarised_river_has_its_known_value() {
        let board = "Jd 8c 5h 3s 2d";
        let (oop, ip) = (
            Fixture::hands(&[("AA,QQ", 1.0)], board),
            Fixture::hands(&[("KK", 1.0)], board),
        );
        let config = Fixture::config(board).with_target_exploitability(0.1);
        let result = RiverSolver::new(config.clone(), oop.clone(), ip.clone())
            .unwrap()
            .solve();
        assert!(result.exploitability <= 0.1, "{}", result.exploitability);
        let score = Solver::new_weighted(config, oop, ip)
            .unwrap()
            .score(&result.equilibrium)
            .unwrap();
        assert!((score.value - 50.0).abs() < 0.2, "{score:?}");
    }

    /// The pair solver has its own best response. It must give the same number,
    /// after each iteration and for each variant.
    #[test]
    fn exploitability_is_that_of_the_pair_solver() {
        let (config, oop, ip) = Fixture::wet();
        let judge = Solver::new_weighted(config.clone(), oop.clone(), ip.clone()).unwrap();
        for variant in [CfrVariant::Vanilla, CfrVariant::CfrPlus, CfrVariant::default()] {
            let config = config.clone().with_cfr_variant(variant.clone());
            let mut solver = RiverSolver::new(config, oop.clone(), ip.clone()).unwrap();
            for _ in 0..4 {
                let theirs = judge.score(&solver.equilibrium()).unwrap().exploitability;
                let gap = (solver.exploitability() - theirs).abs();
                assert!(gap < 1e-9, "{variant:?}, {}: {gap}", solver.iteration());
                solver.iterate();
            }
        }
    }

    #[test]
    fn the_ends_of_the_hand_are_those_of_a_loop_over_pairs() {
        let (config, oop, ip) = Fixture::wet();
        let board = config.board;
        let solver = RiverSolver::new(config, oop, ip).unwrap();
        for me in 0..2 {
            let (mine, theirs) = (&solver.seats[me], &solver.seats[1 - me]);
            #[allow(clippy::cast_precision_loss)]
            let reach: Vec<f64> = (0..theirs.hands.len()).map(|place| 0.1 + place as f64).collect();
            let rank = |hand: &Two| Seven::from_case_and_board(hand, &board).hand_rank_value();
            for (spot, is_fold) in [
                (
                    Spot::Fold {
                        winner: 0,
                        half_pot: 7.0,
                    },
                    true,
                ),
                (Spot::Showdown { half_pot: 7.0 }, false),
            ] {
                let mut values = vec![f64::NAN; mine.hands.len()];
                solver.payoff(spot, me, &reach, &mut values);
                for (hand, value) in mine.hands.iter().zip(&values) {
                    let expected: f64 = theirs
                        .hands
                        .iter()
                        .zip(&reach)
                        .filter(|(other, _)| !hand.to_arr().iter().any(|card| other.contains_card(*card)))
                        .map(|(other, chance)| {
                            let wins = if is_fold {
                                me == 0
                            } else if rank(hand) == rank(other) {
                                return 0.0;
                            } else {
                                rank(hand) < rank(other)
                            };
                            if wins { 7.0 * chance } else { -7.0 * chance }
                        })
                        .sum();
                    assert!(
                        (value - expected).abs() < 1e-9,
                        "{spot:?} {hand}: {value}, not {expected}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_variant_gets_to_the_target() {
        let (config, oop, ip) = Fixture::wet();
        for variant in [CfrVariant::Vanilla, CfrVariant::CfrPlus, CfrVariant::default()] {
            let config = config
                .clone()
                .with_cfr_variant(variant.clone())
                .with_max_iterations(5_000)
                .with_target_exploitability(1.0);
            let result = RiverSolver::new(config, oop.clone(), ip.clone()).unwrap().solve();
            assert!(result.exploitability <= 1.0, "{variant:?}: {}", result.exploitability);
            assert!(result.iterations < 5_000, "{variant:?}");
        }
    }

    #[test]
    fn solve_checks_only_as_often_as_it_is_told() {
        let (config, oop, ip) = Fixture::wet();
        let config = config
            .with_check_every(7)
            .with_max_iterations(100)
            .with_target_exploitability(1e9);
        let mut solver = RiverSolver::new(config, oop, ip).unwrap();
        assert_eq!(solver.solve().iterations, 7);
    }

    #[test]
    fn two_runs_give_the_same_bits() {
        let (config, oop, ip) = Fixture::wet();
        let mut one = RiverSolver::new(config, oop, ip).unwrap();
        let mut two = one.clone();
        for _ in 0..20 {
            one.iterate();
            two.iterate();
        }
        let bits = |solver: &RiverSolver| -> Vec<u64> {
            let sums = solver.regrets.iter().chain(&solver.strategy_sum);
            sums.map(|number| number.to_bits()).collect()
        };
        assert_eq!(bits(&one), bits(&two));
    }

    #[test]
    fn the_size_of_the_weights_does_not_matter() {
        let (config, oop, ip) = Fixture::wet();
        let times = |range: &WeightedHands, factor: f64| {
            let hands = range.as_slice().iter().map(|(hand, weight)| (*hand, weight * factor));
            WeightedHands::new(hands.collect()).unwrap()
        };
        let mut one = RiverSolver::new(config.clone(), oop.clone(), ip.clone()).unwrap();
        let mut two = RiverSolver::new(config, times(&oop, 2.0_f64.powi(-600)), times(&ip, 2.0_f64.powi(600))).unwrap();
        one.iterate();
        two.iterate();
        assert_eq!(one.exploitability().to_bits(), two.exploitability().to_bits());
    }

    #[test]
    fn every_strategy_adds_up_to_one() {
        let (config, oop, ip) = Fixture::wet();
        let mut solver = RiverSolver::new(config, oop, ip).unwrap();
        for _ in 0..10 {
            solver.iterate();
        }
        let equilibrium = solver.equilibrium();
        for (index, spot) in solver.spots.iter().enumerate() {
            if let Spot::Action { seat, actions, .. } = spot {
                for hand in &solver.seats[*seat].hands {
                    let row = equilibrium.get(NodeId::new(index), hand).unwrap();
                    assert_eq!(row.len(), *actions);
                    assert!((row.as_slice().iter().sum::<f64>() - 1.0).abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn bad_input_is_refused() {
        let board = Fixture::WET;
        let refused = |board: &str, oop: &WeightedHands, ip: &WeightedHands| {
            matches!(
                RiverSolver::new(Fixture::config(board), oop.clone(), ip.clone()),
                Err(SolverError::Range(_))
            )
        };
        let aces = Fixture::hands(&[("AA", 1.0)], board);
        let kings = Fixture::hands(&[("KK", 1.0)], board);
        let one = WeightedHands::new(vec![(Two::HAND_AS_AH, 1.0)]).unwrap();
        assert!(!refused(board, &aces, &kings));
        assert!(refused("As Th 8c 7h 2s", &aces, &kings), "a hand on the board");
        assert!(refused("Jh Th 8c 7h", &aces, &kings), "no river");
        assert!(refused(board, &one, &one), "the same hand twice");
        assert!(refused(board, &aces, &WeightedHands::uniform(&Combos::default(), &[])));
        // Only Qs Jd against Kh Tc can be dealt.
        let range = |likely: &str, rare: &str| {
            let hand = |text: &str| Two::from_str(text).unwrap();
            WeightedHands::new(vec![(hand(likely), 1.0), (hand(rare), 1e-200)]).unwrap()
        };
        let (oop, ip) = (range("As Kh", "Qs Jd"), range("As Qs", "Kh Tc"));
        assert!(refused(board, &oop, &ip), "too little weight");
    }
}
