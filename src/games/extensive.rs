//! Small two-player games in extensive form, and the exact best response to a strategy.
//!
//! [`ExtensiveGame`] describes a game as states, chance outcomes, actions,
//! information sets and payoffs. Nothing in it knows about cards.
//! [`KuhnGame`](crate::games::kuhn::KuhnGame) and
//! [`LeducGame`](crate::games::leduc::LeducGame) implement it. See
//! `docs/epics/EPIC-127_Leduc_and_the_Game_Trait.md`.
//!
//! # Examples
//!
//! ```
//! use pkcore::games::extensive::{BestResponse, TabularProfile};
//! use pkcore::games::kuhn::{KuhnGame, KuhnStrategy};
//!
//! let equilibrium = TabularProfile::from(&KuhnStrategy::gto(0.2).unwrap());
//! let gap = BestResponse::nash_gap(&KuhnGame, &equilibrium).unwrap();
//! assert!(gap.nash_conv.abs() < 1e-12);
//! ```

use std::collections::BTreeMap;

use crate::PKError;

// ── ExtensiveGame ────────────────────────────────────────────────────────────

/// Whose move it is at a state.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::{ExtensiveGame, Turn};
/// use pkcore::games::kuhn::KuhnGame;
///
/// assert_eq!(KuhnGame.turn(&KuhnGame.root()), Turn::Chance);
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Turn {
    /// A deal. See [`ExtensiveGame::chance_outcomes`].
    Chance,
    /// Player 0 or player 1 decides.
    Player(usize),
    /// The game is over. See [`ExtensiveGame::payoff`].
    Terminal,
}

/// A two-player zero-sum game in extensive form with perfect recall.
///
/// Perfect recall means a player never forgets what they knew or did.
/// [`BestResponse`] relies on it, and returns an error for a game without it.
///
/// # Domain
///
/// - **Role:** specification
/// - **Invariants:**
///   - the probabilities of a chance node sum to 1
///   - the two payoffs sum to zero
///   - two states of one player share an info set if and only if that player
///     cannot tell them apart
///
/// # Examples
///
/// Player 0 calls a coin that is already in the air:
///
/// ```
/// use pkcore::PKError;
/// use pkcore::games::extensive::{BestResponse, ExtensiveGame, TabularProfile, Turn};
///
/// struct CoinFlip;
///
/// #[derive(Clone)]
/// enum Flip { InTheAir, Landed(bool), Called(bool) }
///
/// impl ExtensiveGame for CoinFlip {
///     type State = Flip;
///     type Action = bool;
///     type InfoSet = ();
///
///     fn root(&self) -> Flip { Flip::InTheAir }
///     fn turn(&self, state: &Flip) -> Turn {
///         match state {
///             Flip::InTheAir => Turn::Chance,
///             Flip::Landed(_) => Turn::Player(0),
///             Flip::Called(_) => Turn::Terminal,
///         }
///     }
///     fn chance_outcomes(&self, _: &Flip) -> Vec<(Flip, f64)> {
///         vec![(Flip::Landed(true), 0.5), (Flip::Landed(false), 0.5)]
///     }
///     fn legal_actions(&self, _: &Flip) -> Vec<bool> { vec![true, false] }
///     fn apply(&self, state: &Flip, call: bool) -> Result<Flip, PKError> {
///         match state {
///             Flip::Landed(heads) => Ok(Flip::Called(*heads == call)),
///             _ => Err(PKError::InvalidAction),
///         }
///     }
///     fn info_set(&self, _: &Flip, _: usize) -> Result<(), PKError> { Ok(()) }
///     fn payoff(&self, state: &Flip) -> Result<[f64; 2], PKError> {
///         match state {
///             Flip::Called(true) => Ok([1.0, -1.0]),
///             Flip::Called(false) => Ok([-1.0, 1.0]),
///             _ => Err(PKError::InvalidAction),
///         }
///     }
/// }
///
/// // The coin is hidden, so even the best call is worth nothing.
/// let uniform = TabularProfile::uniform(&CoinFlip).unwrap();
/// assert_eq!(BestResponse::value(&CoinFlip, &uniform, 0).unwrap(), 0.0);
/// ```
pub trait ExtensiveGame {
    /// A full position, hidden information included.
    type State: Clone;
    /// A player's move. A deal is not an action.
    type Action: Copy + Eq + std::fmt::Debug;
    /// What one player knows. `Ord`, so tables iterate in a fixed order.
    type InfoSet: Clone + Ord + std::fmt::Debug;

    /// The state before anything has happened.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::{KuhnGame, KuhnNode};
    ///
    /// assert_eq!(KuhnGame.root(), KuhnNode::Deal);
    /// ```
    fn root(&self) -> Self::State;

    /// Whose move it is.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{ExtensiveGame, Turn};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let (dealt, _) = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(0);
    /// assert_eq!(KuhnGame.turn(&dealt), Turn::Player(0));
    /// ```
    fn turn(&self, state: &Self::State) -> Turn;

    /// Child states of a chance node, each with its probability. Empty elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(KuhnGame.chance_outcomes(&KuhnGame.root()).len(), 6);
    /// ```
    fn chance_outcomes(&self, state: &Self::State) -> Vec<(Self::State, f64)>;

    /// What everyone sees of each outcome of a deal.
    ///
    /// `None` is a private deal, and the default. Otherwise there is one key for
    /// each entry of [`chance_outcomes`](Self::chance_outcomes), in the same
    /// order. Outcomes that look the same to someone who sees no private card
    /// share a key. A game that deals a private and a public card at once must
    /// split it into two chance states.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::KuhnGame;
    /// use pkcore::games::leduc::{LeducAction, LeducGame};
    ///
    /// assert_eq!(KuhnGame.public_outcomes(&KuhnGame.root()), None);
    ///
    /// // A Jack each, then check, check. The Jacks are gone, so four cards are left.
    /// let game = LeducGame::default();
    /// let mut state = game.chance_outcomes(&game.root()).remove(0).0;
    /// for _ in 0..2 {
    ///     state = game.apply(&state, LeducAction::Check).unwrap();
    /// }
    /// assert_eq!(game.public_outcomes(&state), Some(vec![1, 1, 2, 2]));
    /// ```
    fn public_outcomes(&self, state: &Self::State) -> Option<Vec<u32>> {
        let _ = state;
        None
    }

    /// Legal actions at a decision node, in a fixed order. Empty elsewhere.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::{KuhnAction, KuhnGame};
    ///
    /// let (dealt, _) = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(0);
    /// assert_eq!(KuhnGame.legal_actions(&dealt), [KuhnAction::Check, KuhnAction::Bet]);
    /// ```
    fn legal_actions(&self, state: &Self::State) -> Vec<Self::Action>;

    /// The state after `action`.
    ///
    /// # Errors
    ///
    /// Returns an error if `action` is not legal at `state`.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{ExtensiveGame, Turn};
    /// use pkcore::games::kuhn::{KuhnAction, KuhnGame};
    ///
    /// let (dealt, _) = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(0);
    /// let bet = KuhnGame.apply(&dealt, KuhnAction::Bet).unwrap();
    /// assert_eq!(KuhnGame.turn(&bet), Turn::Player(1));
    /// ```
    fn apply(&self, state: &Self::State, action: Self::Action) -> Result<Self::State, PKError>;

    /// What `player` knows at `state`.
    ///
    /// # Errors
    ///
    /// Returns an error if `player` is not 0 or 1, or knows nothing yet
    /// because no card is dealt.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// let (dealt, _) = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(0);
    /// assert_eq!(KuhnGame.info_set(&dealt, 0).unwrap().to_string(), "J[]");
    /// ```
    fn info_set(&self, state: &Self::State, player: usize) -> Result<Self::InfoSet, PKError>;

    /// Net chips for player 0 and player 1 at a terminal state.
    ///
    /// # Errors
    ///
    /// Returns an error if `state` is not terminal.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::ExtensiveGame;
    /// use pkcore::games::kuhn::{KuhnAction, KuhnGame};
    ///
    /// let (dealt, _) = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(0);
    /// let bet = KuhnGame.apply(&dealt, KuhnAction::Bet).unwrap();
    /// let fold = KuhnGame.apply(&bet, KuhnAction::Fold).unwrap();
    /// assert_eq!(KuhnGame.payoff(&fold).unwrap(), [1.0, -1.0]);
    /// ```
    fn payoff(&self, state: &Self::State) -> Result<[f64; 2], PKError>;
}

// ── GamePath ─────────────────────────────────────────────────────────────────

/// Plays a game along a list of branch positions.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::{ExtensiveGame, GamePath};
/// use pkcore::games::kuhn::KuhnGame;
///
/// assert_eq!(GamePath::state(&KuhnGame, &[]).unwrap(), KuhnGame.root());
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct GamePath;

impl GamePath {
    /// The state at the end of `path`. Each entry is a position in
    /// [`ExtensiveGame::chance_outcomes`] or in [`ExtensiveGame::legal_actions`].
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidPosition`] if a position is past the last branch
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{ExtensiveGame, GamePath, Turn};
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// // The first deal, a bet, a fold.
    /// let end = GamePath::state(&KuhnGame, &[0, 1, 0]).unwrap();
    /// assert_eq!(KuhnGame.turn(&end), Turn::Terminal);
    /// assert_eq!(KuhnGame.payoff(&end).unwrap(), [1.0, -1.0]);
    /// ```
    pub fn state<G: ExtensiveGame>(game: &G, path: &[usize]) -> Result<G::State, PKError> {
        let mut state = game.root();
        for branch in path {
            state = match game.turn(&state) {
                Turn::Chance => game
                    .chance_outcomes(&state)
                    .into_iter()
                    .nth(*branch)
                    .map(|(next, _)| next),
                Turn::Player(_) => match game.legal_actions(&state).get(*branch) {
                    Some(action) => Some(game.apply(&state, *action)?),
                    None => None,
                },
                Turn::Terminal => None,
            }
            .ok_or(PKError::InvalidPosition)?;
        }
        Ok(state)
    }
}

// ── TabularProfile ───────────────────────────────────────────────────────────

/// A strategy for both players: for each info set, one probability per legal
/// action, in [`ExtensiveGame::legal_actions`] order.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - every row is a probability distribution
///   - a missing info set is an error to its reader, never "uniform"
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::TabularProfile;
///
/// let mut profile = TabularProfile::default();
/// profile.set("facing a bet", vec![0.25, 0.75]).unwrap();
/// assert_eq!(profile.get(&"facing a bet"), Some([0.25, 0.75].as_slice()));
/// assert_eq!(profile.get(&"first to act"), None);
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TabularProfile<I: Ord> {
    probs: BTreeMap<I, Vec<f64>>,
}

impl<I: Ord> Default for TabularProfile<I> {
    fn default() -> Self {
        TabularProfile { probs: BTreeMap::new() }
    }
}

impl<I: Ord + Clone> TabularProfile<I> {
    /// The profile that plays every legal action equally often, at every info
    /// set of `game`. Its [`len`](Self::len) is the game's info-set count.
    ///
    /// # Errors
    ///
    /// Passes on any error from `game`. Returns [`PKError::InvalidAction`] for
    /// a decision node with no legal action.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    /// use pkcore::games::kuhn::KuhnGame;
    ///
    /// assert_eq!(TabularProfile::uniform(&KuhnGame).unwrap().len(), 12);
    /// ```
    pub fn uniform<G: ExtensiveGame<InfoSet = I>>(game: &G) -> Result<Self, PKError> {
        let mut profile = TabularProfile::default();
        let mut pending = vec![game.root()];
        while let Some(state) = pending.pop() {
            match game.turn(&state) {
                Turn::Chance => pending.extend(game.chance_outcomes(&state).into_iter().map(|(child, _)| child)),
                Turn::Player(player) => {
                    let actions = game.legal_actions(&state);
                    let count = u32::try_from(actions.len()).map_err(|_| PKError::InvalidLength)?;
                    if count == 0 {
                        return Err(PKError::InvalidAction);
                    }
                    profile.set(
                        game.info_set(&state, player)?,
                        vec![1.0 / f64::from(count); actions.len()],
                    )?;
                    for action in actions {
                        pending.push(game.apply(&state, action)?);
                    }
                }
                Turn::Terminal => {}
            }
        }
        Ok(profile)
    }

    /// Sets the action probabilities at `info_set`, replacing any old row.
    ///
    /// A profile does not know its game, so a row with too many or too few
    /// actions is caught by [`BestResponse`], not here.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidLength`] if `probs` is empty
    /// - [`PKError::InvalidFrequency`] if an entry is negative or not finite,
    ///   or the sum is not 1 within `1e-9`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::PKError;
    /// use pkcore::games::extensive::TabularProfile;
    ///
    /// let mut profile = TabularProfile::default();
    /// assert!(profile.set("a", vec![0.5, 0.5]).is_ok());
    /// assert_eq!(profile.set("b", vec![0.5, 0.4]), Err(PKError::InvalidFrequency));
    /// ```
    pub fn set(&mut self, info_set: I, probs: Vec<f64>) -> Result<(), PKError> {
        if probs.is_empty() {
            return Err(PKError::InvalidLength);
        }
        Distribution::check(probs.iter().copied())?;
        self.probs.insert(info_set, probs);
        Ok(())
    }

    /// The action probabilities at `info_set`, or `None` if it was never set.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    ///
    /// let profile: TabularProfile<u8> = TabularProfile::default();
    /// assert_eq!(profile.get(&0), None);
    /// ```
    #[must_use]
    pub fn get(&self, info_set: &I) -> Option<&[f64]> {
        self.probs.get(info_set).map(Vec::as_slice)
    }

    /// Every info set and its row, in key order.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    ///
    /// let mut profile = TabularProfile::default();
    /// profile.set(2, vec![1.0]).unwrap();
    /// profile.set(1, vec![1.0]).unwrap();
    /// assert_eq!(profile.iter().map(|(key, _)| *key).collect::<Vec<_>>(), [1, 2]);
    /// ```
    pub fn iter(&self) -> impl Iterator<Item = (&I, &[f64])> {
        self.probs.iter().map(|(info_set, probs)| (info_set, probs.as_slice()))
    }

    /// The number of info sets.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    ///
    /// let mut profile = TabularProfile::default();
    /// profile.set("a", vec![1.0]).unwrap();
    /// assert_eq!(profile.len(), 1);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.probs.len()
    }

    /// `true` if no info set has a row.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::TabularProfile;
    ///
    /// assert!(TabularProfile::<u8>::default().is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.probs.is_empty()
    }

    /// Builds a profile from rows the caller already knows are distributions.
    pub(crate) fn from_valid_rows(rows: impl IntoIterator<Item = (I, Vec<f64>)>) -> Self {
        TabularProfile {
            probs: rows.into_iter().collect(),
        }
    }
}

/// The one test for "these numbers are probabilities that sum to 1".
pub(crate) struct Distribution;

impl Distribution {
    pub(crate) const TOLERANCE: f64 = 1e-9;

    pub(crate) fn check(probs: impl Iterator<Item = f64>) -> Result<(), PKError> {
        let mut sum = 0.0;
        for prob in probs {
            if !prob.is_finite() || prob < 0.0 {
                return Err(PKError::InvalidFrequency);
            }
            sum += prob;
        }
        if (sum - 1.0).abs() > Self::TOLERANCE {
            return Err(PKError::InvalidFrequency);
        }
        Ok(())
    }
}

// ── NashGap ──────────────────────────────────────────────────────────────────

/// How far a profile is from equilibrium, in both common conventions.
///
/// `KuhnCfr::exploitability` equals [`nash_conv`](Self::nash_conv). The
/// hold'em solver's number equals [`exploitability`](Self::exploitability).
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - `exploitability` is half of `nash_conv`
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::NashGap;
///
/// let gap = NashGap::new([0.5, 0.25]);
/// assert_eq!(gap.nash_conv, 0.75);
/// assert_eq!(gap.exploitability, 0.375);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NashGap {
    /// Value the best responder gets as player 0, then as player 1.
    pub best_response: [f64; 2],
    /// The two best-response values added. Zero at equilibrium.
    pub nash_conv: f64,
    /// Half of `nash_conv`: the average gain of a best responder.
    pub exploitability: f64,
}

impl NashGap {
    /// Builds the gap from the best-response value of each player.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::NashGap;
    ///
    /// assert_eq!(NashGap::new([1.0, -1.0]).nash_conv, 0.0);
    /// ```
    #[must_use]
    pub fn new(best_response: [f64; 2]) -> Self {
        let nash_conv = best_response[0] + best_response[1];
        NashGap {
            best_response,
            nash_conv,
            exploitability: nash_conv / 2.0,
        }
    }
}

impl std::fmt::Display for NashGap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "nash_conv {:.6}, exploitability {:.6}",
            self.nash_conv, self.exploitability
        )
    }
}

// ── BestResponse ─────────────────────────────────────────────────────────────

/// The exact best reply to a profile, for any [`ExtensiveGame`].
///
/// The responder picks one action per info set, not one per state, so it never
/// uses a card it cannot see. Ties go to the first legal action.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - one action per info set
///   - a missing opponent info set is an error
///   - a game without perfect recall is an error
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::{BestResponse, TabularProfile};
/// use pkcore::games::kuhn::KuhnGame;
///
/// let uniform = TabularProfile::uniform(&KuhnGame).unwrap();
/// let gap = BestResponse::nash_gap(&KuhnGame, &uniform).unwrap();
/// assert!(gap.nash_conv > 0.0);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct BestResponse;

impl BestResponse {
    /// Value of the best reply by `player` to `profile`. Only the opponent's
    /// rows of `profile` are read.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidPosition`] if `player` is not 0 or 1
    /// - [`PKError::Incomplete`] if the opponent has an info set with no row
    /// - [`PKError::InvalidLength`] if a row does not match the legal actions
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - [`PKError::Misaligned`] if the game does not have perfect recall
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{BestResponse, TabularProfile};
    /// use pkcore::games::kuhn::{KuhnGame, KuhnStrategy};
    ///
    /// let equilibrium = TabularProfile::from(&KuhnStrategy::default());
    /// let value = BestResponse::value(&KuhnGame, &equilibrium, 0).unwrap();
    /// assert!((value + 1.0 / 18.0).abs() < 1e-12);
    /// ```
    pub fn value<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
        player: usize,
    ) -> Result<f64, PKError> {
        let tree = ResponseTree::build(game, profile, player)?;
        Ok(tree.value(tree.root, &tree.choices()))
    }

    /// The reply itself: one action with probability 1 at each info set of `player`.
    ///
    /// # Errors
    ///
    /// The same as [`BestResponse::value`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{BestResponse, TabularProfile};
    /// use pkcore::games::kuhn::{KuhnAction, KuhnCard, KuhnGame, KuhnHistory, KuhnInfoSet};
    ///
    /// let uniform = TabularProfile::uniform(&KuhnGame).unwrap();
    /// let reply = BestResponse::strategy(&KuhnGame, &uniform, 1).unwrap();
    ///
    /// // A King always calls a bet.
    /// let king = KuhnInfoSet::new(KuhnCard::King, KuhnHistory::new().push(KuhnAction::Bet));
    /// assert_eq!(reply.get(&king), Some([0.0, 1.0].as_slice()));
    /// ```
    pub fn strategy<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
        player: usize,
    ) -> Result<TabularProfile<G::InfoSet>, PKError> {
        let tree = ResponseTree::build(game, profile, player)?;
        let choices = tree.choices();
        Ok(TabularProfile::from_valid_rows(tree.index.into_iter().map(
            |(info_set, set)| {
                let mut row = vec![0.0; tree.sets[set].actions];
                row[choices[set]] = 1.0;
                (info_set, row)
            },
        )))
    }

    /// How far `profile` is from equilibrium.
    ///
    /// # Errors
    ///
    /// The same as [`BestResponse::value`].
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{BestResponse, TabularProfile};
    /// use pkcore::games::kuhn::{KuhnGame, KuhnStrategy};
    ///
    /// let equilibrium = TabularProfile::from(&KuhnStrategy::default());
    /// let gap = BestResponse::nash_gap(&KuhnGame, &equilibrium).unwrap();
    /// assert!(gap.nash_conv.abs() < 1e-12);
    /// ```
    pub fn nash_gap<G: ExtensiveGame>(game: &G, profile: &TabularProfile<G::InfoSet>) -> Result<NashGap, PKError> {
        Ok(NashGap::new([
            Self::value(game, profile, 0)?,
            Self::value(game, profile, 1)?,
        ]))
    }
}

/// One node of the game as the responder sees it.
enum ResponseNode {
    Leaf(f64),
    /// Chance or the opponent: children with their weights.
    Average(Vec<(usize, f64)>),
    /// The responder: an entry in `sets`, and one child per action.
    Choice {
        set: usize,
        children: Vec<usize>,
    },
}

/// The responder's states at one info set.
struct ResponseSet {
    actions: usize,
    /// The responder's previous set and action. Perfect recall means every
    /// state in the set has the same one.
    previous: Option<(usize, usize)>,
    /// Each state's children, with the probability that chance and the
    /// opponent reach the state.
    states: Vec<(Vec<usize>, f64)>,
}

/// The whole game tree, with the opponent's strategy folded into the weights.
struct ResponseTree<I: Ord> {
    root: usize,
    nodes: Vec<ResponseNode>,
    /// A set always comes after the responder's previous set.
    sets: Vec<ResponseSet>,
    index: BTreeMap<I, usize>,
}

impl<I: Ord + Clone> ResponseTree<I> {
    fn build<G: ExtensiveGame<InfoSet = I>>(
        game: &G,
        profile: &TabularProfile<I>,
        player: usize,
    ) -> Result<Self, PKError> {
        if player > 1 {
            return Err(PKError::InvalidPosition);
        }
        let mut tree = ResponseTree {
            root: 0,
            nodes: vec![],
            sets: vec![],
            index: BTreeMap::new(),
        };
        tree.root = tree.grow(game, profile, player, &game.root(), 1.0, None)?;
        Ok(tree)
    }

    /// Adds `state` and everything below it. Returns the node's index.
    fn grow<G: ExtensiveGame<InfoSet = I>>(
        &mut self,
        game: &G,
        profile: &TabularProfile<I>,
        player: usize,
        state: &G::State,
        reach: f64,
        previous: Option<(usize, usize)>,
    ) -> Result<usize, PKError> {
        let node = match game.turn(state) {
            Turn::Terminal => ResponseNode::Leaf(game.payoff(state)?[player]),
            Turn::Chance => {
                let outcomes = game.chance_outcomes(state);
                Distribution::check(outcomes.iter().map(|(_, prob)| *prob))?;
                let mut children = Vec::with_capacity(outcomes.len());
                for (child, prob) in &outcomes {
                    children.push((self.grow(game, profile, player, child, reach * prob, previous)?, *prob));
                }
                ResponseNode::Average(children)
            }
            Turn::Player(actor) if actor == player => {
                let actions = game.legal_actions(state);
                let set = self.enter_set(game.info_set(state, player)?, actions.len(), previous)?;
                let mut children = Vec::with_capacity(actions.len());
                for (choice, action) in actions.into_iter().enumerate() {
                    let child = game.apply(state, action)?;
                    children.push(self.grow(game, profile, player, &child, reach, Some((set, choice)))?);
                }
                self.sets[set].states.push((children.clone(), reach));
                ResponseNode::Choice { set, children }
            }
            Turn::Player(opponent) => {
                let actions = game.legal_actions(state);
                let row = profile
                    .get(&game.info_set(state, opponent)?)
                    .ok_or(PKError::Incomplete)?;
                if row.len() != actions.len() {
                    return Err(PKError::InvalidLength);
                }
                let mut children = Vec::with_capacity(actions.len());
                for (action, prob) in actions.into_iter().zip(row) {
                    let child = game.apply(state, action)?;
                    children.push((self.grow(game, profile, player, &child, reach * prob, previous)?, *prob));
                }
                ResponseNode::Average(children)
            }
        };
        self.nodes.push(node);
        Ok(self.nodes.len() - 1)
    }

    /// Finds or adds the set for `info_set`, and checks that the state fits it.
    fn enter_set(&mut self, info_set: I, actions: usize, previous: Option<(usize, usize)>) -> Result<usize, PKError> {
        if actions == 0 {
            return Err(PKError::InvalidAction);
        }
        let next = self.sets.len();
        let set = *self.index.entry(info_set).or_insert(next);
        if set == next {
            self.sets.push(ResponseSet {
                actions,
                previous,
                states: vec![],
            });
        }
        if self.sets[set].previous != previous {
            return Err(PKError::Misaligned);
        }
        if self.sets[set].actions != actions {
            return Err(PKError::InvalidLength);
        }
        Ok(set)
    }

    /// The best action at each set. Later sets first, so every choice below a
    /// set is settled before the set itself.
    fn choices(&self) -> Vec<usize> {
        let mut choices = vec![0; self.sets.len()];
        for (index, set) in self.sets.iter().enumerate().rev() {
            let mut best = f64::NEG_INFINITY;
            for action in 0..set.actions {
                let value: f64 = set
                    .states
                    .iter()
                    .map(|(children, reach)| reach * self.value(children[action], &choices))
                    .sum();
                if value > best {
                    best = value;
                    choices[index] = action;
                }
            }
        }
        choices
    }

    fn value(&self, node: usize, choices: &[usize]) -> f64 {
        match &self.nodes[node] {
            ResponseNode::Leaf(value) => *value,
            ResponseNode::Average(children) => children
                .iter()
                .map(|(child, weight)| weight * self.value(*child, choices))
                .sum(),
            ResponseNode::Choice { set, children } => self.value(children[choices[*set]], choices),
        }
    }
}

// ── ProfileValue ─────────────────────────────────────────────────────────────

/// What a profile is worth, when both players follow it.
///
/// [`BestResponse`] says what a player could win. This says what they do win.
/// The game does not need perfect recall.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - a missing info set is an error, even one that is never reached
///   - an info set that chance and the opponent never lead to has no value
///
/// # Examples
///
/// ```
/// use pkcore::games::extensive::{ProfileValue, TabularProfile};
/// use pkcore::games::kuhn::KuhnGame;
///
/// // Two players who pick at random: acting first wins an eighth of a chip.
/// let uniform = TabularProfile::uniform(&KuhnGame).unwrap();
/// let value = ProfileValue::of(&KuhnGame, &uniform).unwrap();
/// assert!((value[0] - 0.125).abs() < 1e-12);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct ProfileValue;

impl ProfileValue {
    /// Expected payoff of each player when both follow `profile`.
    ///
    /// # Errors
    ///
    /// - [`PKError::InvalidPosition`] if a third player acts
    /// - [`PKError::Incomplete`] if an info set has no row
    /// - [`PKError::InvalidLength`] if a row does not match the legal actions
    /// - [`PKError::InvalidFrequency`] if a chance node is not a distribution
    /// - any error from `game`
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{ProfileValue, TabularProfile};
    /// use pkcore::games::kuhn::{KuhnGame, KuhnStrategy};
    ///
    /// let equilibrium = TabularProfile::from(&KuhnStrategy::gto(0.2).unwrap());
    /// let value = ProfileValue::of(&KuhnGame, &equilibrium).unwrap();
    /// assert!((value[0] + 1.0 / 18.0).abs() < 1e-12);
    /// ```
    pub fn of<G: ExtensiveGame>(game: &G, profile: &TabularProfile<G::InfoSet>) -> Result<[f64; 2], PKError> {
        ValueWalk::new(game, profile, None).visit(&game.root(), 1.0, [1.0, 1.0], false)
    }

    /// Value of each legal action at `info_set`, to the player who acts there,
    /// in [`ExtensiveGame::legal_actions`] order. Both players follow `profile`
    /// afterwards.
    ///
    /// The states of the info set are weighted by chance and the opponent. The
    /// player's own part is left out, so a spot they choose to avoid still has
    /// a value. `None` means chance and the opponent never lead there.
    ///
    /// # Errors
    ///
    /// The same as [`ProfileValue::of`], and [`PKError::Misaligned`] if
    /// `info_set` is not in the game, belongs to both players, or comes up twice
    /// in one play.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::games::extensive::{ProfileValue, TabularProfile};
    /// use pkcore::games::kuhn::{KuhnAction, KuhnCard, KuhnGame, KuhnHistory, KuhnInfoSet, KuhnStrategy};
    ///
    /// let equilibrium = TabularProfile::from(&KuhnStrategy::gto(0.2).unwrap());
    /// let facing_a_bet = KuhnHistory::new().push(KuhnAction::Bet);
    /// let queen = KuhnInfoSet::new(KuhnCard::Queen, facing_a_bet);
    ///
    /// // Fold and Call are worth the same, so a Queen may mix them.
    /// let values = ProfileValue::actions(&KuhnGame, &equilibrium, &queen).unwrap().unwrap();
    /// assert!((values[0] - values[1]).abs() < 1e-12);
    /// ```
    pub fn actions<G: ExtensiveGame>(
        game: &G,
        profile: &TabularProfile<G::InfoSet>,
        info_set: &G::InfoSet,
    ) -> Result<Option<Vec<f64>>, PKError> {
        let mut walk = ValueWalk::new(game, profile, Some(info_set));
        walk.visit(&game.root(), 1.0, [1.0, 1.0], false)?;
        let spot = walk.spot.ok_or(PKError::Misaligned)?;
        if spot.weight > 0.0 {
            Ok(Some(spot.sums.iter().map(|sum| sum / spot.weight).collect()))
        } else {
            Ok(None)
        }
    }
}

/// What [`ValueWalk`] has added up at the info set it looks for.
struct SpotSums {
    player: usize,
    /// Chance times the opponent's reach, over the states seen so far.
    weight: f64,
    /// For each action, its value times the weight of the state.
    sums: Vec<f64>,
}

/// One pass over the whole game with both players' strategies.
struct ValueWalk<'a, G: ExtensiveGame> {
    game: &'a G,
    profile: &'a TabularProfile<G::InfoSet>,
    target: Option<&'a G::InfoSet>,
    spot: Option<SpotSums>,
}

impl<'a, G: ExtensiveGame> ValueWalk<'a, G> {
    fn new(game: &'a G, profile: &'a TabularProfile<G::InfoSet>, target: Option<&'a G::InfoSet>) -> Self {
        ValueWalk {
            game,
            profile,
            target,
            spot: None,
        }
    }

    /// Value of `state` to each player. `reach` is each player's own part in
    /// getting here, and `passed` says whether this play went through the target.
    fn visit(&mut self, state: &G::State, chance: f64, reach: [f64; 2], passed: bool) -> Result<[f64; 2], PKError> {
        match self.game.turn(state) {
            Turn::Terminal => self.game.payoff(state),
            Turn::Chance => {
                let outcomes = self.game.chance_outcomes(state);
                Distribution::check(outcomes.iter().map(|(_, prob)| *prob))?;
                let mut total = [0.0; 2];
                for (child, prob) in &outcomes {
                    let value = self.visit(child, chance * prob, reach, passed)?;
                    total = Self::add(total, *prob, value);
                }
                Ok(total)
            }
            Turn::Player(player) => {
                if player > 1 {
                    return Err(PKError::InvalidPosition);
                }
                let info_set = self.game.info_set(state, player)?;
                let actions = self.game.legal_actions(state);
                let row = self.profile.get(&info_set).ok_or(PKError::Incomplete)?;
                if row.len() != actions.len() {
                    return Err(PKError::InvalidLength);
                }
                let here = self.target == Some(&info_set);
                if here && passed {
                    return Err(PKError::Misaligned);
                }
                let mut total = [0.0; 2];
                let mut values = Vec::with_capacity(actions.len());
                for (action, prob) in actions.into_iter().zip(row) {
                    let mut next = reach;
                    next[player] *= prob;
                    let value = self.visit(&self.game.apply(state, action)?, chance, next, passed || here)?;
                    total = Self::add(total, *prob, value);
                    values.push(value[player]);
                }
                if here {
                    self.record(player, chance * reach[1 - player], &values)?;
                }
                Ok(total)
            }
        }
    }

    fn add(total: [f64; 2], prob: f64, value: [f64; 2]) -> [f64; 2] {
        [total[0] + prob * value[0], total[1] + prob * value[1]]
    }

    /// Adds one state of the target info set.
    fn record(&mut self, player: usize, weight: f64, values: &[f64]) -> Result<(), PKError> {
        let spot = self.spot.get_or_insert_with(|| SpotSums {
            player,
            weight: 0.0,
            sums: vec![0.0; values.len()],
        });
        if spot.player != player {
            return Err(PKError::Misaligned);
        }
        spot.weight += weight;
        for (sum, value) in spot.sums.iter_mut().zip(values) {
            *sum += weight * value;
        }
        Ok(())
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
#[allow(non_snake_case)]
mod games__extensive__tests {
    use super::*;
    use crate::games::kuhn::{KuhnAction, KuhnCard, KuhnGame, KuhnHistory, KuhnInfoSet, KuhnStrategy};
    use crate::games::leduc::LeducGame;

    const KUHN_VALUE: f64 = -1.0 / 18.0;

    /// Kuhn spots by card and betting so far.
    struct Spot;

    impl Spot {
        fn at(card: KuhnCard, history: &[KuhnAction]) -> KuhnInfoSet {
            let history = history
                .iter()
                .fold(KuhnHistory::new(), |so_far, action| so_far.push(*action));
            KuhnInfoSet::new(card, history)
        }

        fn equilibrium(alpha: f64) -> TabularProfile<KuhnInfoSet> {
            TabularProfile::from(&KuhnStrategy::gto(alpha).unwrap())
        }
    }

    /// Checks the walk against the separate best-response code.
    struct CrossCheck;

    impl CrossCheck {
        /// Playing the best reply must earn exactly what `BestResponse` says it earns.
        fn best_reply_earns_its_value<G: ExtensiveGame>(game: &G, profile: &TabularProfile<G::InfoSet>) {
            for player in [0, 1] {
                let mut played = profile.clone();
                let reply = BestResponse::strategy(game, profile, player).unwrap();
                for (info_set, row) in reply.iter() {
                    played.set(info_set.clone(), row.to_vec()).unwrap();
                }
                let earned = ProfileValue::of(game, &played).unwrap()[player];
                let promised = BestResponse::value(game, profile, player).unwrap();
                assert!(
                    (earned - promised).abs() < 1e-12,
                    "player {player}: {earned} != {promised}"
                );
            }
        }
    }

    /// Player 0 calls a fair coin it cannot see. Right wins a chip, wrong loses one.
    ///
    /// `forgetful` breaks perfect recall on purpose: player 0 is asked twice at one info set.
    struct HiddenCoin {
        forgetful: bool,
    }

    #[derive(Clone)]
    struct Coin {
        heads: Option<bool>,
        calls: Vec<bool>,
    }

    impl HiddenCoin {
        fn calls_needed(&self) -> usize {
            if self.forgetful { 2 } else { 1 }
        }
    }

    impl ExtensiveGame for HiddenCoin {
        type State = Coin;
        type Action = bool;
        type InfoSet = u8;

        fn root(&self) -> Coin {
            Coin {
                heads: None,
                calls: vec![],
            }
        }

        fn turn(&self, state: &Coin) -> Turn {
            match state.heads {
                None => Turn::Chance,
                Some(_) if state.calls.len() < self.calls_needed() => Turn::Player(0),
                Some(_) => Turn::Terminal,
            }
        }

        fn chance_outcomes(&self, state: &Coin) -> Vec<(Coin, f64)> {
            [true, false]
                .into_iter()
                .map(|heads| {
                    let calls = state.calls.clone();
                    (
                        Coin {
                            heads: Some(heads),
                            calls,
                        },
                        0.5,
                    )
                })
                .collect()
        }

        fn legal_actions(&self, state: &Coin) -> Vec<bool> {
            match self.turn(state) {
                Turn::Player(_) => vec![true, false],
                _ => vec![],
            }
        }

        fn apply(&self, state: &Coin, action: bool) -> Result<Coin, PKError> {
            let mut next = state.clone();
            next.calls.push(action);
            Ok(next)
        }

        fn info_set(&self, _state: &Coin, _player: usize) -> Result<u8, PKError> {
            Ok(0)
        }

        fn payoff(&self, state: &Coin) -> Result<[f64; 2], PKError> {
            let won = state.heads == state.calls.last().copied();
            Ok(if won { [1.0, -1.0] } else { [-1.0, 1.0] })
        }
    }

    #[test]
    fn profile_returns_the_row_that_was_set() {
        let mut profile = TabularProfile::default();
        assert!(profile.is_empty());
        profile.set("a", vec![0.25, 0.75]).unwrap();
        assert_eq!(profile.get(&"a"), Some([0.25, 0.75].as_slice()));
        assert_eq!(profile.get(&"b"), None);
        assert_eq!(profile.len(), 1);
        assert!(!profile.is_empty());
    }

    #[test]
    fn profile_replaces_a_row() {
        let mut profile = TabularProfile::default();
        profile.set("a", vec![1.0, 0.0]).unwrap();
        profile.set("a", vec![0.0, 1.0]).unwrap();
        assert_eq!(profile.get(&"a"), Some([0.0, 1.0].as_slice()));
        assert_eq!(profile.len(), 1);
    }

    #[test]
    fn profile_iterates_in_key_order() {
        let mut profile = TabularProfile::default();
        for key in ["c", "a", "b"] {
            profile.set(key, vec![1.0]).unwrap();
        }
        let keys: Vec<&str> = profile.iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, ["a", "b", "c"]);
    }

    #[test]
    fn profile_rejects_an_empty_row() {
        let mut profile = TabularProfile::default();
        assert_eq!(profile.set("a", vec![]), Err(PKError::InvalidLength));
        assert!(profile.is_empty());
    }

    #[test]
    fn profile_rejects_a_row_that_is_not_a_distribution() {
        let mut profile = TabularProfile::default();
        for row in [
            vec![0.5, 0.4],
            vec![0.5, 0.500_000_01],
            vec![1.5, -0.5],
            vec![f64::NAN, 1.0],
            vec![f64::INFINITY],
        ] {
            assert_eq!(profile.set("a", row.clone()), Err(PKError::InvalidFrequency), "{row:?}");
        }
        assert!(profile.is_empty());
    }

    #[test]
    fn uniform_profile_gives_each_action_the_same_weight() {
        let profile = TabularProfile::uniform(&HiddenCoin { forgetful: false }).unwrap();
        assert_eq!(profile.len(), 1);
        assert_eq!(profile.get(&0), Some([0.5, 0.5].as_slice()));
    }

    #[test]
    fn best_response_cannot_see_hidden_information() {
        // A per-state choice would win every flip, for a value of 1.
        let game = HiddenCoin { forgetful: false };
        let value = BestResponse::value(&game, &TabularProfile::default(), 0).unwrap();
        assert!(value.abs() < 1e-12, "{value}");
    }

    #[test]
    fn a_row_with_the_wrong_length_is_an_error() {
        let game = HiddenCoin { forgetful: false };
        let mut profile = TabularProfile::default();
        profile.set(0, vec![1.0]).unwrap();
        assert_eq!(BestResponse::value(&game, &profile, 1), Err(PKError::InvalidLength));
    }

    #[test]
    fn a_third_player_is_an_error() {
        let game = HiddenCoin { forgetful: false };
        let profile = TabularProfile::uniform(&game).unwrap();
        assert_eq!(BestResponse::value(&game, &profile, 2), Err(PKError::InvalidPosition));
    }

    #[test]
    fn a_game_without_perfect_recall_is_an_error() {
        let game = HiddenCoin { forgetful: true };
        let profile = TabularProfile::uniform(&game).unwrap();
        assert_eq!(BestResponse::value(&game, &profile, 0), Err(PKError::Misaligned));
    }

    #[test]
    fn nash_gap_from_best_responses() {
        let gap = NashGap::new([0.5, 0.25]);
        assert_eq!(gap.best_response, [0.5, 0.25]);
        assert!((gap.nash_conv - 0.75).abs() < 1e-12);
        assert!((gap.exploitability - 0.375).abs() < 1e-12);
        assert_eq!(gap.to_string(), "nash_conv 0.750000, exploitability 0.375000");
    }

    #[test]
    fn every_kuhn_equilibrium_is_worth_minus_one_eighteenth() {
        for alpha in [0.0, 0.1, 0.2, 1.0 / 3.0] {
            let value = ProfileValue::of(&KuhnGame, &Spot::equilibrium(alpha)).unwrap();
            assert!((value[0] - KUHN_VALUE).abs() < 1e-12, "alpha {alpha}: {value:?}");
        }
    }

    #[test]
    fn uniform_kuhn_is_worth_one_eighth() {
        let value = ProfileValue::of(&KuhnGame, &TabularProfile::uniform(&KuhnGame).unwrap()).unwrap();
        assert!((value[0] - 0.125).abs() < 1e-12, "{value:?}");
    }

    #[test]
    fn the_values_add_to_zero() {
        let kuhn = ProfileValue::of(&KuhnGame, &TabularProfile::uniform(&KuhnGame).unwrap()).unwrap();
        assert!((kuhn[0] + kuhn[1]).abs() < 1e-12 && kuhn[0] != 0.0, "{kuhn:?}");
        let game = LeducGame::default();
        let leduc = ProfileValue::of(&game, &TabularProfile::uniform(&game).unwrap()).unwrap();
        assert!((leduc[0] + leduc[1]).abs() < 1e-12 && leduc[0] != 0.0, "{leduc:?}");
    }

    #[test]
    fn a_best_reply_earns_its_value_in_kuhn() {
        CrossCheck::best_reply_earns_its_value(&KuhnGame, &TabularProfile::uniform(&KuhnGame).unwrap());
    }

    #[test]
    fn a_best_reply_earns_its_value_in_leduc() {
        let game = LeducGame::default();
        CrossCheck::best_reply_earns_its_value(&game, &TabularProfile::uniform(&game).unwrap());
    }

    #[test]
    fn mixed_actions_are_worth_the_same() {
        use KuhnAction::{Bet, Check};
        let profile = Spot::equilibrium(0.2);
        for (card, history) in [
            (KuhnCard::Jack, vec![]),
            (KuhnCard::King, vec![]),
            (KuhnCard::Jack, vec![Check]),
            (KuhnCard::Queen, vec![Bet]),
            (KuhnCard::Queen, vec![Check, Bet]),
        ] {
            let values = ProfileValue::actions(&KuhnGame, &profile, &Spot::at(card, &history))
                .unwrap()
                .unwrap();
            assert_eq!(values.len(), 2);
            assert!((values[0] - values[1]).abs() < 1e-12, "{card} {history:?}: {values:?}");
        }
    }

    #[test]
    fn a_jack_loses_more_by_calling() {
        let jack = Spot::at(KuhnCard::Jack, &[KuhnAction::Bet]);
        let values = ProfileValue::actions(&KuhnGame, &Spot::equilibrium(0.2), &jack)
            .unwrap()
            .unwrap();
        // Fold loses the ante. Call always meets a better card and loses two.
        assert!(
            (values[0] + 1.0).abs() < 1e-12 && (values[1] + 2.0).abs() < 1e-12,
            "{values:?}"
        );
    }

    #[test]
    fn a_spot_the_player_avoids_still_has_a_value() {
        // At alpha 1/3 a King always bets, so it never gets to face a bet.
        let king = Spot::at(KuhnCard::King, &[KuhnAction::Check, KuhnAction::Bet]);
        let values = ProfileValue::actions(&KuhnGame, &Spot::equilibrium(1.0 / 3.0), &king)
            .unwrap()
            .unwrap();
        assert!(
            (values[0] + 1.0).abs() < 1e-12 && (values[1] - 2.0).abs() < 1e-12,
            "{values:?}"
        );
    }

    #[test]
    fn an_unreached_info_set_has_no_value() {
        // At alpha 0 player 0 never bets, so player 1 never faces a bet.
        let queen = Spot::at(KuhnCard::Queen, &[KuhnAction::Bet]);
        assert_eq!(
            ProfileValue::actions(&KuhnGame, &Spot::equilibrium(0.0), &queen),
            Ok(None)
        );
    }

    #[test]
    fn an_info_set_the_game_does_not_have_is_an_error() {
        let nowhere = Spot::at(KuhnCard::Queen, &[KuhnAction::Bet, KuhnAction::Bet]);
        assert_eq!(
            ProfileValue::actions(&KuhnGame, &Spot::equilibrium(0.2), &nowhere),
            Err(PKError::Misaligned)
        );
    }

    #[test]
    fn an_info_set_seen_twice_in_one_play_is_an_error() {
        let game = HiddenCoin { forgetful: true };
        let profile = TabularProfile::uniform(&game).unwrap();
        assert_eq!(ProfileValue::actions(&game, &profile, &0), Err(PKError::Misaligned));
    }

    #[test]
    fn a_profile_that_does_not_fit_the_game_has_no_value() {
        let game = HiddenCoin { forgetful: false };
        assert_eq!(
            ProfileValue::of(&game, &TabularProfile::default()),
            Err(PKError::Incomplete)
        );
        let mut profile = TabularProfile::default();
        profile.set(0, vec![1.0]).unwrap();
        assert_eq!(ProfileValue::of(&game, &profile), Err(PKError::InvalidLength));
    }

    #[test]
    fn an_empty_path_is_the_root() {
        assert_eq!(GamePath::state(&KuhnGame, &[]), Ok(KuhnGame.root()));
    }

    #[test]
    fn a_path_plays_to_its_state() {
        let dealt = KuhnGame.chance_outcomes(&KuhnGame.root()).remove(4).0;
        let bet = KuhnGame.apply(&dealt, KuhnAction::Bet).unwrap();
        let call = KuhnGame.apply(&bet, KuhnAction::Call).unwrap();
        assert_eq!(GamePath::state(&KuhnGame, &[4, 1, 1]), Ok(call));
    }

    #[test]
    fn a_position_past_the_end_is_an_error() {
        // No such deal, no such action, and a move after the end.
        for path in [[6].as_slice(), &[0, 2], &[0, 1, 0, 0]] {
            assert_eq!(
                GamePath::state(&KuhnGame, path),
                Err(PKError::InvalidPosition),
                "{path:?}"
            );
        }
    }
}
