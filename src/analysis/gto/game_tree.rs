//! Game tree representation for the GTO solver.
//!
//! The tree is a flat arena (`Vec<Node>`) indexed by [`NodeId`]. This avoids
//! recursive `Box` pointers and gives cache-friendly traversal — important
//! when CFR iterates the same tree thousands of times.
//!
//! # Tree Shape
//!
//! Three node kinds cover every position in a poker game tree:
//!
//! - [`Node::Action`] — a player must act; holds the available [`Action`]s
//!   and one child [`NodeId`] per action.
//! - [`Node::Chance`] — a card is dealt from the deck; one child per possible
//!   runout card. Used for flop, turn, and river deal nodes.
//! - [`Node::Terminal`] — the hand is over; stores the final pot and whether
//!   the outcome was a fold or showdown.
//!
//! # Building a Tree
//!
//! Two builders are provided:
//!
//! - [`GameTree::build_river`] — river-only tree; no chance nodes. The board
//!   is fully run out (5 cards), so there is nothing left to deal.
//! - [`GameTree::build_turn`] — turn+river tree; a [`Node::Chance`] node is
//!   inserted at every "both players see showdown" continuation on the turn
//!   street, fanning out to one river action subtree per possible runout card
//!   (48 cards when the known board has 4 cards).
//!
//! ```
//! use pkcore::analysis::gto::combos::Combos;
//! use pkcore::analysis::gto::game_tree::GameTree;
//! use pkcore::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
//! use pkcore::play::board::Board;
//! use std::str::FromStr;
//!
//! let config = SolverConfig::new(
//!     Combos::from_str("AA,KK").unwrap_or_default(),
//!     Combos::from_str("QQ,JJ").unwrap_or_default(),
//!     Board::from_str("Ah Kd 5c 2s 7h").unwrap_or_default(),
//!     1_000,
//!     200,
//! );
//! let tree = GameTree::build_river(&config);
//! assert!(tree.len() > 0);
//! ```

use crate::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
use crate::card::Card;
use crate::deck::Deck;
use crate::play::phases::PhaseHoldem;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashSet;
use std::fmt;

// ── NodeId ───────────────────────────────────────────────────────────────────

/// An opaque index into a [`GameTree`]'s node arena.
///
/// Using a newtype prevents accidentally indexing the arena with an unrelated
/// `usize`.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::NodeId;
/// let root = NodeId::new(0);
/// assert_eq!(root.as_usize(), 0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(usize);

impl NodeId {
    /// Creates a `NodeId` from a raw arena index.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::NodeId;
    /// assert_eq!(NodeId::new(42).as_usize(), 42);
    /// ```
    #[must_use]
    pub fn new(idx: usize) -> Self {
        Self(idx)
    }

    /// Returns the underlying arena index.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::NodeId;
    /// assert_eq!(NodeId::new(7).as_usize(), 7);
    /// ```
    #[must_use]
    pub fn as_usize(self) -> usize {
        self.0
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Node({})", self.0)
    }
}

// serde_json requires HashMap keys to be strings. NodeId serializes as its
// raw index (e.g. `"3"`) so it round-trips cleanly as a JSON object key.
impl Serialize for NodeId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0.to_string())
    }
}

impl<'de> Deserialize<'de> for NodeId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = String::deserialize(d)?;
        raw.parse::<usize>().map(NodeId).map_err(serde::de::Error::custom)
    }
}

// ── Player ───────────────────────────────────────────────────────────────────

/// The two players in a heads-up solver run.
///
/// [`Player::Oop`] (out-of-position) acts first on each post-flop street.
/// [`Player::Ip`] (in-position) acts last and has the informational advantage.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::Player;
/// assert_eq!(Player::Oop.other(), Player::Ip);
/// assert_eq!(Player::Ip.other(), Player::Oop);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    /// Out-of-position player — acts first post-flop.
    Oop,
    /// In-position player — acts last post-flop.
    Ip,
}

impl Player {
    /// Returns the opposing player.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::Player;
    /// assert_eq!(Player::Oop.other(), Player::Ip);
    /// ```
    #[must_use]
    pub fn other(self) -> Self {
        match self {
            Player::Oop => Player::Ip,
            Player::Ip => Player::Oop,
        }
    }
}

impl fmt::Display for Player {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Player::Oop => write!(f, "OOP"),
            Player::Ip => write!(f, "IP"),
        }
    }
}

// ── Action ───────────────────────────────────────────────────────────────────

/// An action a player can take at a decision node.
///
/// [`Action::Bet`] and [`Action::Raise`] carry a [`BetSize`] expressing the
/// sizing as an exact rational fraction of the pot.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::Action;
/// use pkcore::analysis::gto::solver_config::BetSize;
///
/// let actions = vec![Action::Check, Action::Bet(BetSize::half_pot())];
/// assert_eq!(actions.len(), 2);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Pass without adding chips (only available when no bet is outstanding).
    Check,
    /// Abandon the hand; the opponent wins the pot.
    Fold,
    /// Match the outstanding bet exactly.
    Call,
    /// Open aggression: place a bet of `BetSize` × pot.
    Bet(BetSize),
    /// Raise an outstanding bet by `BetSize` × the pot after a call. Only offered
    /// on the river, with
    /// [`BetSizings::river_raise`](crate::analysis::gto::solver_config::BetSizings::river_raise).
    Raise(BetSize),
    /// Bet or raise with every chip that is left. Only offered with
    /// [`BetSizings::all_in`](crate::analysis::gto::solver_config::BetSizings::all_in);
    /// a listed size that caps to the stack keeps its `Bet` or `Raise`.
    AllIn,
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Check => write!(f, "Check"),
            Action::Fold => write!(f, "Fold"),
            Action::Call => write!(f, "Call"),
            Action::Bet(size) => write!(f, "Bet {size}"),
            Action::Raise(size) => write!(f, "Raise {size}"),
            Action::AllIn => write!(f, "All-in"),
        }
    }
}

// ── TerminalOutcome ───────────────────────────────────────────────────────────

/// The result at a terminal node.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::{Player, TerminalOutcome};
/// let outcome = TerminalOutcome::Fold { winner: Player::Ip };
/// assert!(matches!(outcome, TerminalOutcome::Fold { .. }));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerminalOutcome {
    /// One player folded; `winner` collects the pot.
    Fold {
        /// The player who did **not** fold.
        winner: Player,
    },
    /// Both players checked or called to showdown; best hand wins.
    Showdown,
}

// ── Node types ────────────────────────────────────────────────────────────────

/// A decision node: a player chooses from `actions`, each leading to a child.
///
/// `actions[i]` leads to `children[i]`; the two vecs are always the same length.
///
/// # Domain
///
/// - **Role:** value object
/// - **Invariants:**
///   - `actions[i]` leads to `children[i]`
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::{Action, ActionNode, NodeId, Player};
/// use pkcore::analysis::gto::solver_config::BetSize;
///
/// let node = ActionNode {
///     player: Player::Oop,
///     pot: 100,
///     actions: vec![Action::Check, Action::Bet(BetSize::half_pot())],
///     children: vec![NodeId::new(1), NodeId::new(2)],
/// };
/// assert_eq!(node.actions.len(), node.children.len());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionNode {
    /// Which player acts at this node.
    pub player: Player,
    /// Chips in the pot when this player acts.
    pub pot: u64,
    /// Available actions, in order.
    pub actions: Vec<Action>,
    /// Child node for each action (`actions[i]` → `children[i]`).
    pub children: Vec<NodeId>,
}

/// A chance node: a card is dealt, branching on every possible runout card.
///
/// One child per distinct card that can legally appear given the board and
/// ranges already in play.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::{ChanceNode, NodeId};
/// use pkcore::play::phases::PhaseHoldem;
///
/// let node = ChanceNode { street: PhaseHoldem::Turn, children: vec![] };
/// assert_eq!(node.street, PhaseHoldem::Turn);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChanceNode {
    /// The street being dealt at this node.
    pub street: PhaseHoldem,
    /// `(card, child_node)` pairs for every possible runout card.
    pub children: Vec<(Card, NodeId)>,
}

/// A terminal node: the hand is over.
///
/// For multi-street trees (turn solve), `runout_river` holds the specific river
/// card dealt at the chance node that led to this terminal. The showdown map is
/// keyed by `(oop_hand, ip_hand, runout_river)` so the right pre-computed rank
/// comparison is used. River-only trees always have `runout_river: None`.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::{Player, TerminalNode, TerminalOutcome};
///
/// let node = TerminalNode { outcome: TerminalOutcome::Showdown, pot: 200, runout_river: None };
/// assert_eq!(node.pot, 200);
/// assert!(node.runout_river.is_none());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerminalNode {
    /// How the hand ended.
    pub outcome: TerminalOutcome,
    /// Total chips in the pot at the end of the hand. An uncalled bet goes
    /// back to the bettor, so a fold terminal holds the pot before that bet.
    pub pot: u64,
    /// The river card dealt at the chance node leading to this terminal.
    ///
    /// `None` in river-only trees (board already fully run out). `Some(card)` in
    /// turn trees, where one of 48 possible river runout cards was dealt.
    pub runout_river: Option<Card>,
}

// ── Node ─────────────────────────────────────────────────────────────────────

/// A single node in the game tree.
///
/// # Domain
///
/// - **Role:** value object
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::game_tree::{Node, TerminalNode, TerminalOutcome};
///
/// let node = Node::Terminal(TerminalNode {
///     outcome: TerminalOutcome::Showdown,
///     pot: 200,
///     runout_river: None,
/// });
/// assert!(node.is_terminal());
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node {
    /// A player decision point.
    Action(ActionNode),
    /// A card-deal point (chance node).
    Chance(ChanceNode),
    /// The hand is over.
    Terminal(TerminalNode),
}

impl Node {
    /// Returns `true` if this is a terminal node.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::{Node, TerminalNode, TerminalOutcome};
    ///
    /// let t = Node::Terminal(TerminalNode { outcome: TerminalOutcome::Showdown, pot: 0, runout_river: None });
    /// assert!(t.is_terminal());
    /// ```
    #[must_use]
    pub fn is_terminal(&self) -> bool {
        matches!(self, Node::Terminal(_))
    }

    /// Returns `true` if this is an action (decision) node.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::{Action, ActionNode, Node, NodeId, Player};
    ///
    /// let node = Node::Action(ActionNode {
    ///     player: Player::Oop,
    ///     pot: 100,
    ///     actions: vec![Action::Check],
    ///     children: vec![NodeId::new(1)],
    /// });
    /// assert!(node.is_action());
    /// ```
    #[must_use]
    pub fn is_action(&self) -> bool {
        matches!(self, Node::Action(_))
    }

    /// Returns `true` if this is a chance (card-deal) node.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::{ChanceNode, Node};
    /// use pkcore::play::phases::PhaseHoldem;
    ///
    /// let node = Node::Chance(ChanceNode { street: PhaseHoldem::Turn, children: vec![] });
    /// assert!(node.is_chance());
    /// ```
    #[must_use]
    pub fn is_chance(&self) -> bool {
        matches!(self, Node::Chance(_))
    }
}

/// The bets one street offers.
#[derive(Clone, Copy)]
struct Offer<'a> {
    sizes: &'a [BetSize],
    all_in: bool,
    /// Offer one raise over a bet.
    raise: bool,
}

impl<'a> Offer<'a> {
    fn turn(sizings: &'a BetSizings) -> Self {
        Offer {
            sizes: &sizings.turn,
            all_in: sizings.all_in,
            raise: false,
        }
    }

    fn river(sizings: &'a BetSizings) -> Self {
        Offer {
            sizes: &sizings.river,
            all_in: sizings.all_in,
            raise: sizings.river_raise,
        }
    }

    /// What is left to offer after a raise.
    fn after_raise(self) -> Self {
        Offer { raise: false, ..self }
    }
}

// ── GameTree ─────────────────────────────────────────────────────────────────

/// An arena-based game tree.
///
/// All nodes are stored in a flat `Vec<Node>` and referenced by [`NodeId`].
/// The root is always at index 0 after construction.
///
/// Build with [`GameTree::build_river`] for a river-only solve.
///
/// # Domain
///
/// - **Role:** cohesive mechanism
/// - **Invariants:**
///   - the root is at index 0
///
/// # Examples
/// ```
/// use pkcore::analysis::gto::combos::Combos;
/// use pkcore::analysis::gto::game_tree::GameTree;
/// use pkcore::analysis::gto::solver_config::SolverConfig;
/// use pkcore::play::board::Board;
///
/// let config = SolverConfig::new(
///     Combos::default(), Combos::default(),
///     Board::default(), 500, 100,
/// );
/// let tree = GameTree::build_river(&config);
/// assert!(tree.len() > 1);
/// ```
#[derive(Clone, Debug)]
pub struct GameTree {
    nodes: Vec<Node>,
}

impl GameTree {
    /// Returns the number of nodes in the tree.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::GameTree;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// let tree = GameTree::build_river(&config);
    /// assert!(tree.len() > 0);
    /// ```
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns `true` if the tree contains no nodes.
    ///
    /// A correctly built tree always has at least one node.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::GameTree;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// assert!(!GameTree::build_river(&config).is_empty());
    /// ```
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns a reference to the node at `id`, or `None` if out of range.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::{GameTree, NodeId};
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// let tree = GameTree::build_river(&config);
    /// assert!(tree.get(NodeId::new(0)).is_some());
    /// assert!(tree.get(NodeId::new(9999)).is_none());
    /// ```
    #[must_use]
    pub fn get(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id.as_usize())
    }

    /// Returns the root node of the tree.
    ///
    /// The root is always the first node inserted (index 0), which is always
    /// OOP's opening action on the target street.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::{GameTree, Node};
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// let tree = GameTree::build_river(&config);
    /// assert!(tree.root().is_action());
    /// ```
    #[must_use]
    pub fn root(&self) -> &Node {
        // Safety: build functions always push at least the root node.
        &self.nodes[0]
    }

    /// Returns the [`NodeId`] of the root node.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::game_tree::{GameTree, NodeId};
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// assert_eq!(GameTree::build_river(&config).root_id(), NodeId::new(0));
    /// ```
    #[must_use]
    pub fn root_id(&self) -> NodeId {
        NodeId::new(0)
    }

    /// Counts all terminal nodes in the tree.
    ///
    /// Useful for verifying that the tree has the right number of leaf nodes
    /// for a given bet sizing configuration.
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::GameTree;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// let tree = GameTree::build_river(&config);
    /// assert!(tree.count_terminals() > 0);
    /// ```
    #[must_use]
    pub fn count_terminals(&self) -> usize {
        self.nodes.iter().filter(|n| n.is_terminal()).count()
    }

    /// Builds a river-only game tree from the solver configuration.
    ///
    /// The board is already fully run out (5 cards), so no chance nodes are
    /// needed. The tree covers all check/bet/call/fold sequences, and one raise
    /// over each bet with
    /// [`BetSizings::river_raise`](crate::analysis::gto::solver_config::BetSizings::river_raise).
    ///
    /// OOP acts first. Tree shape for `n` bet sizes, without the raise:
    ///
    /// ```text
    /// OOP: [Check, Bet(s1), ..., Bet(sn)]
    ///   Check → IP: [Check, Bet(s1), ..., Bet(sn)]
    ///     Check        → Terminal(Showdown)
    ///     Bet(si)      → OOP: [Fold, Call]
    ///       Fold → Terminal(Fold, winner=IP)
    ///       Call → Terminal(Showdown)
    ///   Bet(si) → IP: [Fold, Call]
    ///     Fold → Terminal(Fold, winner=OOP)
    ///     Call → Terminal(Showdown)
    /// ```
    ///
    /// # Examples
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::{GameTree, Node, Player};
    /// use pkcore::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// ).with_bet_sizings(BetSizings::uniform(vec![BetSize::half_pot()]));
    ///
    /// let tree = GameTree::build_river(&config);
    ///
    /// // Root is OOP's opening action
    /// if let Node::Action(root) = tree.root() {
    ///     assert_eq!(root.player, Player::Oop);
    ///     assert_eq!(root.actions.len(), 2); // Check + Bet(1/2)
    /// }
    ///
    /// // A bet is capped by the effective stack: stack 100, pot 500, 2x pot.
    /// let short = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 100, 500,
    /// ).with_bet_sizings(BetSizings::uniform(vec![BetSize::two_pot()]));
    /// let tree = GameTree::build_river(&short);
    /// if let Node::Action(root) = tree.root() {
    ///     if let Some(Node::Action(facing)) = tree.get(root.children[1]) {
    ///         assert_eq!(facing.pot, 600); // 500 + an all-in of 100
    ///     }
    /// }
    /// ```
    ///
    /// Every bet is capped at the chips the players have left
    /// (`effective_stack` less what earlier streets put in). A bet that comes
    /// to zero chips is dropped, and sizes that cap to the same all-in keep one
    /// `Bet` action, labelled with the smallest size. Raises follow the same rules.
    /// There is no minimum raise.
    #[must_use]
    pub fn build_river(config: &SolverConfig) -> Self {
        let mut nodes: Vec<Node> = Vec::new();

        // Children are pushed before their parent, so the root is the last
        // node pushed. After building we reverse the arena and remap all
        // NodeId references so the root lands at index 0.
        Self::build_open_node(
            &mut nodes,
            Player::Oop,
            config.pot,
            config.effective_stack,
            Offer::river(&config.bet_sizings),
            false,
            None,
        );

        Self::reverse_and_remap(nodes)
    }

    /// Builds a turn+river game tree from the solver configuration.
    ///
    /// The known board has 4 cards (flop + turn). At every point where a
    /// river-only tree would produce a showdown terminal, this builder instead
    /// inserts a [`Node::Chance`] node with one child per possible river runout
    /// card (all 52 cards minus the 4 known board cards = 48 cards). Each child
    /// subtree is a complete river action tree using `config.bet_sizings.river`.
    ///
    /// Folds during the turn betting round produce immediate
    /// [`TerminalOutcome::Fold`] nodes — no river card is dealt.
    ///
    /// Showdown terminals under a chance node carry `runout_river: Some(card)`,
    /// enabling the solver to look up the correct pre-computed hand comparison
    /// for that specific runout.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::{GameTree, Node};
    /// use pkcore::analysis::gto::solver_config::{BetSize, BetSizings, SolverConfig};
    /// use pkcore::play::board::Board;
    /// use std::str::FromStr;
    ///
    /// // Board only needs flop + turn; river is ignored in build_turn.
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::from_str("2h 3d 4c 5s 6h").unwrap_or_default(),
    ///     1_000,
    ///     200,
    /// ).with_bet_sizings(BetSizings::uniform(vec![BetSize::half_pot()]));
    ///
    /// let tree = GameTree::build_turn(&config);
    /// // Turn tree is larger than a river tree due to the 48-card chance node.
    /// assert!(tree.len() > 10);
    /// assert!(tree.count_chance_nodes() > 0);
    /// ```
    #[must_use]
    pub fn build_turn(config: &SolverConfig) -> Self {
        let known_cards: HashSet<Card> = [
            config.board.flop.first(),
            config.board.flop.second(),
            config.board.flop.third(),
            config.board.turn,
        ]
        .into_iter()
        .collect();

        // Enumerate all river runout candidates: 52 cards minus the 4 known board cards.
        // Hand-card conflicts are filtered at traversal time (per hand pair), not here.
        let runout_cards: Vec<Card> = Deck::as_vec()
            .into_iter()
            .filter(|c| !known_cards.contains(c))
            .collect();

        let mut nodes: Vec<Node> = Vec::new();
        Self::build_open_node(
            &mut nodes,
            Player::Oop,
            config.pot,
            config.effective_stack,
            Offer::turn(&config.bet_sizings),
            false,
            Some((&runout_cards, Offer::river(&config.bet_sizings))),
        );

        Self::reverse_and_remap(nodes)
    }

    /// Counts all chance nodes in the tree.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::gto::combos::Combos;
    /// use pkcore::analysis::gto::game_tree::GameTree;
    /// use pkcore::analysis::gto::solver_config::SolverConfig;
    /// use pkcore::play::board::Board;
    ///
    /// let config = SolverConfig::new(
    ///     Combos::default(), Combos::default(),
    ///     Board::default(), 500, 100,
    /// );
    /// // River tree has no chance nodes.
    /// assert_eq!(GameTree::build_river(&config).count_chance_nodes(), 0);
    /// ```
    #[must_use]
    pub fn count_chance_nodes(&self) -> usize {
        self.nodes.iter().filter(|n| n.is_chance()).count()
    }

    // ── private tree-building helpers ────────────────────────────────────────

    /// Builds a node where `player` faces no outstanding bet.
    ///
    /// Children are pushed before the parent so the parent can reference them
    /// by id. After the full tree is built the arena is reversed so the root
    /// lands at index 0.
    ///
    /// - `runout` — `None` for a river-only tree (showdown continuations become
    ///   leaf terminals); `Some((cards, river))` for a turn tree (showdown
    ///   continuations become chance nodes fanning out to river action subtrees).
    ///   Using `Option<(&[Card], Offer<'_>)>` rather than a closure avoids
    ///   closure-capture complexity in recursive functions — both the river and
    ///   turn cases share this single helper.
    fn build_open_node(
        nodes: &mut Vec<Node>,
        player: Player,
        pot: u64,
        remaining: u64,
        bets: Offer<'_>,
        oop_checked: bool,
        runout: Option<(&[Card], Offer<'_>)>,
    ) -> NodeId {
        let mut actions: Vec<Action> = Vec::with_capacity(1 + bets.sizes.len());
        let mut children: Vec<NodeId> = Vec::with_capacity(1 + bets.sizes.len());

        // ── Check branch ──────────────────────────────────────────────────
        actions.push(Action::Check);
        let check_child = if oop_checked {
            Self::build_showdown_cont(nodes, pot, remaining, runout)
        } else {
            Self::build_open_node(nodes, player.other(), pot, remaining, bets, true, runout)
        };
        children.push(check_child);

        // ── Bet branches ──────────────────────────────────────────────────
        for (action, bet_chips) in Self::capped_bets(pot, remaining, bets) {
            actions.push(action);
            let bet_child =
                Self::build_facing_bet_node(nodes, player.other(), pot, remaining, bet_chips, player, bets, runout);
            children.push(bet_child);
        }

        let id = NodeId::new(nodes.len());
        nodes.push(Node::Action(ActionNode {
            player,
            pot,
            actions,
            children,
        }));
        id
    }

    /// Builds a node where `player` faces an outstanding bet of `bet_chips`.
    ///
    /// Available actions: Fold, Call, and the raises if `bets` has them. A raise is
    /// a bet into the pot after the call, so its subtree is this same node for
    /// the other player, with no raises left.
    ///
    /// Call leads to a showdown continuation (river terminal or a river chance
    /// node, depending on `runout`). Fold always leads to an immediate fold
    /// terminal — no river card is dealt when a player folds.
    #[allow(clippy::too_many_arguments)] // the state of the hand; no natural grouping
    fn build_facing_bet_node(
        nodes: &mut Vec<Node>,
        player: Player,
        pot: u64,
        remaining: u64,
        bet_chips: u64,
        aggressor: Player,
        bets: Offer<'_>,
        runout: Option<(&[Card], Offer<'_>)>,
    ) -> NodeId {
        // DEFECT_029: the uncalled bet goes back, so the fold pot is `pot`.
        let call_pot = pot + 2 * bet_chips;
        let fold_id = Self::push_terminal(nodes, TerminalOutcome::Fold { winner: aggressor }, pot, None);
        let behind = remaining.saturating_sub(bet_chips);
        let call_id = Self::build_showdown_cont(nodes, call_pot, behind, runout);
        let mut actions = vec![Action::Fold, Action::Call];
        let mut children = vec![fold_id, call_id];
        for (action, raise_chips) in Self::capped_raises(call_pot, behind, bets) {
            actions.push(action);
            children.push(Self::build_facing_bet_node(
                nodes,
                aggressor,
                call_pot,
                behind,
                raise_chips,
                player,
                bets.after_raise(),
                runout,
            ));
        }

        let id = NodeId::new(nodes.len());
        nodes.push(Node::Action(ActionNode {
            player,
            pot: pot + bet_chips,
            actions,
            children,
        }));
        id
    }

    /// Builds the showdown continuation: either a leaf terminal or a chance node.
    ///
    /// - `runout = None` → `Terminal(Showdown)` (river-only tree, board is fixed).
    /// - `runout = Some((cards, river))` → `Chance` node with one river
    ///   action subtree per runout card.
    fn build_showdown_cont(
        nodes: &mut Vec<Node>,
        pot: u64,
        remaining: u64,
        runout: Option<(&[Card], Offer<'_>)>,
    ) -> NodeId {
        match runout {
            None => Self::push_terminal(nodes, TerminalOutcome::Showdown, pot, None),
            Some((runout_cards, river)) => Self::build_river_chance_node(nodes, pot, remaining, runout_cards, river),
        }
    }

    /// Builds a chance node covering all river runout cards, each leading to a
    /// complete river action subtree.
    ///
    /// The chance node is a [`Node::Chance`] with `street = PhaseHoldem::River`
    /// and one `(card, child_id)` pair per runout card. Each river action subtree
    /// is built with `river` and produces showdown terminals that carry
    /// `runout_river: Some(card)`.
    ///
    /// All 48 runout cards are stored in the tree regardless of which hand pair
    /// will traverse it. Conflict filtering (skipping cards that appear in a
    /// player's hole cards) happens at traversal time in the solver, keeping the
    /// tree structure hand-agnostic — one tree serves all hand pairs.
    fn build_river_chance_node(
        nodes: &mut Vec<Node>,
        pot: u64,
        remaining: u64,
        runout_cards: &[Card],
        river: Offer<'_>,
    ) -> NodeId {
        let mut chance_children: Vec<(Card, NodeId)> = Vec::with_capacity(runout_cards.len());
        for &card in runout_cards {
            // Each runout gets its own river action subtree; showdown terminals
            // in this subtree carry `runout_river: Some(card)` so the solver can
            // look up the correct hand comparison in the showdown map.
            let river_root = Self::build_river_subtree_for_runout(nodes, pot, remaining, river, card);
            chance_children.push((card, river_root));
        }
        let id = NodeId::new(nodes.len());
        nodes.push(Node::Chance(ChanceNode {
            street: PhaseHoldem::River,
            children: chance_children,
        }));
        id
    }

    /// Builds a single river action subtree for a specific runout card.
    ///
    /// Identical to `build_open_node` for a river tree, except that showdown
    /// terminals carry `runout_river: Some(card)`.
    fn build_river_subtree_for_runout(
        nodes: &mut Vec<Node>,
        pot: u64,
        remaining: u64,
        river: Offer<'_>,
        card: Card,
    ) -> NodeId {
        Self::build_open_node_with_card(nodes, Player::Oop, pot, remaining, river, false, card)
    }

    /// Like `build_open_node` but records `runout_river = Some(card)` on
    /// showdown terminals. Used for the river action subtrees in turn trees.
    fn build_open_node_with_card(
        nodes: &mut Vec<Node>,
        player: Player,
        pot: u64,
        remaining: u64,
        bets: Offer<'_>,
        oop_checked: bool,
        card: Card,
    ) -> NodeId {
        let mut actions: Vec<Action> = Vec::with_capacity(1 + bets.sizes.len());
        let mut children: Vec<NodeId> = Vec::with_capacity(1 + bets.sizes.len());

        actions.push(Action::Check);
        let check_child = if oop_checked {
            Self::push_terminal(nodes, TerminalOutcome::Showdown, pot, Some(card))
        } else {
            Self::build_open_node_with_card(nodes, player.other(), pot, remaining, bets, true, card)
        };
        children.push(check_child);

        for (action, bet_chips) in Self::capped_bets(pot, remaining, bets) {
            actions.push(action);
            let bet_child = Self::build_facing_bet_node_with_card(
                nodes,
                player.other(),
                pot,
                remaining,
                bet_chips,
                player,
                bets,
                card,
            );
            children.push(bet_child);
        }

        let id = NodeId::new(nodes.len());
        nodes.push(Node::Action(ActionNode {
            player,
            pot,
            actions,
            children,
        }));
        id
    }

    /// Like `build_facing_bet_node` but records `runout_river = Some(card)` on
    /// the call (showdown) terminal.
    #[allow(clippy::too_many_arguments)] // as `build_facing_bet_node`
    fn build_facing_bet_node_with_card(
        nodes: &mut Vec<Node>,
        player: Player,
        pot: u64,
        remaining: u64,
        bet_chips: u64,
        aggressor: Player,
        bets: Offer<'_>,
        card: Card,
    ) -> NodeId {
        let call_pot = pot + 2 * bet_chips;
        let fold_id = Self::push_terminal(nodes, TerminalOutcome::Fold { winner: aggressor }, pot, None);
        let call_id = Self::push_terminal(nodes, TerminalOutcome::Showdown, call_pot, Some(card));
        let behind = remaining.saturating_sub(bet_chips);
        let mut actions = vec![Action::Fold, Action::Call];
        let mut children = vec![fold_id, call_id];
        for (action, raise_chips) in Self::capped_raises(call_pot, behind, bets) {
            actions.push(action);
            children.push(Self::build_facing_bet_node_with_card(
                nodes,
                aggressor,
                call_pot,
                behind,
                raise_chips,
                player,
                bets.after_raise(),
                card,
            ));
        }

        let id = NodeId::new(nodes.len());
        nodes.push(Node::Action(ActionNode {
            player,
            pot: pot + bet_chips,
            actions,
            children,
        }));
        id
    }

    /// The legal bets at an open node: each size in chips, capped at
    /// `remaining` (`DEFECT_045`). A bet of zero chips is dropped. Sizes that cap
    /// to the same all-in keep one action, labelled with the smallest size.
    fn capped_bets(pot: u64, remaining: u64, bets: Offer<'_>) -> Vec<(Action, u64)> {
        let mut capped: Vec<(BetSize, u64)> = Vec::with_capacity(bets.sizes.len());
        for &size in bets.sizes {
            let chips = size.chips(pot).min(remaining);
            if chips == 0 {
                continue;
            }
            match capped.iter_mut().find(|(_, kept)| *kept == chips) {
                Some(kept) if size.chips(pot) < kept.0.chips(pot) => kept.0 = size,
                Some(_) => {}
                None => capped.push((size, chips)),
            }
        }
        let shove = bets.all_in && remaining > 0 && capped.iter().all(|(_, chips)| *chips != remaining);
        capped
            .into_iter()
            .map(|(size, chips)| (Action::Bet(size), chips))
            .chain(shove.then_some((Action::AllIn, remaining)))
            .collect()
    }

    /// The raises over a bet, in chips on top of the call. They are the bets into
    /// `call_pot`, by name.
    fn capped_raises(call_pot: u64, behind: u64, bets: Offer<'_>) -> Vec<(Action, u64)> {
        if !bets.raise {
            return vec![];
        }
        Self::capped_bets(call_pot, behind, bets)
            .into_iter()
            .map(|(action, chips)| match action {
                Action::Bet(size) => (Action::Raise(size), chips),
                other => (other, chips),
            })
            .collect()
    }

    /// Pushes a terminal node and returns its id.
    fn push_terminal(nodes: &mut Vec<Node>, outcome: TerminalOutcome, pot: u64, runout_river: Option<Card>) -> NodeId {
        let id = NodeId::new(nodes.len());
        nodes.push(Node::Terminal(TerminalNode {
            outcome,
            pot,
            runout_river,
        }));
        id
    }

    /// Reverses the node arena (so the root is at index 0) and remaps all child
    /// [`NodeId`] references to the new indices.
    ///
    /// Children are pushed before their parents, so the root is built last and
    /// ends up at the highest index. After reversal: old index `i` → new index
    /// `n - 1 - i`. Both [`ActionNode`] and [`ChanceNode`] children are remapped.
    fn reverse_and_remap(mut nodes: Vec<Node>) -> Self {
        let n = nodes.len();
        nodes.reverse();
        for node in &mut nodes {
            match node {
                Node::Action(a) => {
                    for child in &mut a.children {
                        child.0 = n - 1 - child.0;
                    }
                }
                Node::Chance(c) => {
                    for (_, child) in &mut c.children {
                        child.0 = n - 1 - child.0;
                    }
                }
                Node::Terminal(_) => {}
            }
        }
        Self { nodes }
    }
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::gto::combos::Combos;
    use crate::analysis::gto::solver_config::{BetSizings, SolverConfig};
    use crate::play::board::Board;

    #[test]
    fn all_in_is_offered_once() {
        let labels = |stack: u64, sizes: Vec<BetSize>| -> Vec<Action> {
            let config = SolverConfig::new(Combos::default(), Combos::default(), Board::default(), stack, 100)
                .with_bet_sizings(BetSizings::uniform(sizes).with_all_in(true));
            match GameTree::build_river(&config).root() {
                Node::Action(root) => root.actions.clone(),
                other => panic!("expected an action node, got {other:?}"),
            }
        };
        let half = Action::Bet(BetSize::half_pot());
        let pot = Action::Bet(BetSize::pot());
        assert_eq!(
            labels(500, vec![BetSize::half_pot()]),
            [Action::Check, half, Action::AllIn]
        );
        // Pot is exactly the stack, or caps to it: no second all-in.
        assert_eq!(labels(100, vec![BetSize::pot()]), [Action::Check, pot]);
        assert_eq!(labels(80, vec![BetSize::pot()]), [Action::Check, pot]);
        assert_eq!(labels(0, vec![BetSize::pot()]), [Action::Check]);
        assert_eq!(labels(500, vec![]), [Action::Check, Action::AllIn]);
    }

    #[test]
    fn all_in_costs_the_whole_stack() {
        let config = SolverConfig::new(Combos::default(), Combos::default(), Board::default(), 500, 100)
            .with_bet_sizings(BetSizings::uniform(vec![]).with_all_in(true));
        let tree = GameTree::build_river(&config);
        let Node::Action(root) = tree.root() else {
            panic!("expected an action node");
        };
        assert!(matches!(tree.get(root.children[1]), Some(Node::Action(facing)) if facing.pot == 600));
    }

    #[test]
    fn all_in_off_is_todays_tree() {
        // Check, two bets, for each player: 6 action nodes and 9 terminals.
        let config = SolverConfig::new(Combos::default(), Combos::default(), Board::default(), 500, 100);
        assert_eq!(GameTree::build_river(&config).len(), 15);
        let shove = config.with_bet_sizings(BetSizings::default().with_all_in(true));
        assert_eq!(GameTree::build_river(&shove).len(), 21);
        assert!(GameTree::build_turn(&shove).len() > GameTree::build_river(&shove).len());
    }

    fn config_with_sizes(sizes: Vec<BetSize>) -> SolverConfig {
        SolverConfig::new(Combos::default(), Combos::default(), Board::default(), 500, 100)
            .with_bet_sizings(BetSizings::uniform(sizes))
    }

    // ── NodeId ───────────────────────────────────────────────────────────────

    #[test]
    fn test_node_id_round_trip() {
        assert_eq!(NodeId::new(42).as_usize(), 42);
    }

    #[test]
    fn test_node_id_display() {
        assert_eq!(NodeId::new(3).to_string(), "Node(3)");
    }

    // ── Player ───────────────────────────────────────────────────────────────

    #[test]
    fn test_player_other() {
        assert_eq!(Player::Oop.other(), Player::Ip);
        assert_eq!(Player::Ip.other(), Player::Oop);
    }

    #[test]
    fn test_player_display() {
        assert_eq!(Player::Oop.to_string(), "OOP");
        assert_eq!(Player::Ip.to_string(), "IP");
    }

    // ── Action ───────────────────────────────────────────────────────────────

    #[test]
    fn test_action_display() {
        assert_eq!(Action::Check.to_string(), "Check");
        assert_eq!(Action::Fold.to_string(), "Fold");
        assert_eq!(Action::Call.to_string(), "Call");
        assert_eq!(Action::Bet(BetSize::half_pot()).to_string(), "Bet 1/2 pot");
        assert_eq!(Action::Raise(BetSize::pot()).to_string(), "Raise 1× pot");
    }

    // ── Node helpers ─────────────────────────────────────────────────────────

    #[test]
    fn test_node_is_terminal() {
        let t = Node::Terminal(TerminalNode {
            outcome: TerminalOutcome::Showdown,
            pot: 100,
            runout_river: None,
        });
        assert!(t.is_terminal());
        assert!(!t.is_action());
        assert!(!t.is_chance());
    }

    #[test]
    fn test_node_is_action() {
        let a = Node::Action(ActionNode {
            player: Player::Oop,
            pot: 100,
            actions: vec![Action::Check],
            children: vec![NodeId::new(1)],
        });
        assert!(a.is_action());
        assert!(!a.is_terminal());
        assert!(!a.is_chance());
    }

    // ── GameTree::build_river ─────────────────────────────────────────────────

    #[test]
    fn test_build_river_root_is_oop_action() {
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        match tree.root() {
            Node::Action(n) => assert_eq!(n.player, Player::Oop),
            other => panic!("expected Action node, got {other:?}"),
        }
    }

    #[test]
    fn test_build_river_root_id_is_zero() {
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert_eq!(tree.root_id(), NodeId::new(0));
    }

    #[test]
    fn test_build_river_one_size_root_has_two_actions() {
        // With one bet size: [Check, Bet(1/2)]
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        if let Node::Action(root) = tree.root() {
            assert_eq!(root.actions.len(), 2);
            assert_eq!(root.actions[0], Action::Check);
            assert_eq!(root.actions[1], Action::Bet(BetSize::half_pot()));
        }
    }

    #[test]
    fn test_build_river_two_sizes_root_has_three_actions() {
        // [Check, Bet(1/2), Bet(1)]
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot(), BetSize::pot()]));
        if let Node::Action(root) = tree.root() {
            assert_eq!(root.actions.len(), 3);
        }
    }

    #[test]
    fn test_build_river_no_sizes_check_check_only() {
        // No bet sizes → only Check available; tree = OOP-Check → IP-Check → Showdown
        // 3 nodes: OOP-open, IP-open, Terminal(Showdown)
        let tree = GameTree::build_river(&config_with_sizes(vec![]));
        assert_eq!(tree.count_terminals(), 1);
        assert_eq!(tree.len(), 3);
    }

    #[test]
    fn test_build_river_terminals_one_size() {
        // With 1 bet size:
        // Check-Check=Showdown, Check-Bet-Fold, Check-Bet-Call,
        // Bet-Fold, Bet-Call → 5 terminals
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert_eq!(tree.count_terminals(), 5);
    }

    #[test]
    fn test_build_river_terminals_two_sizes() {
        // With 2 bet sizes:
        // Check-Check, Check-Bet(s1)-Fold, Check-Bet(s1)-Call,
        //              Check-Bet(s2)-Fold, Check-Bet(s2)-Call,
        // Bet(s1)-Fold, Bet(s1)-Call,
        // Bet(s2)-Fold, Bet(s2)-Call → 9 terminals
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot(), BetSize::pot()]));
        assert_eq!(tree.count_terminals(), 9);
    }

    #[test]
    fn test_build_river_get_out_of_range() {
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert!(tree.get(NodeId::new(9999)).is_none());
    }

    #[test]
    fn test_build_river_is_not_empty() {
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert!(!tree.is_empty());
    }

    #[test]
    fn test_build_river_bet_fold_terminal_winner_is_oop() {
        // OOP bets → IP folds → OOP wins
        let config = config_with_sizes(vec![BetSize::half_pot()]);
        let tree = GameTree::build_river(&config);

        // Root children: [Check→node, Bet→facing_node]
        let root = match tree.root() {
            Node::Action(n) => n,
            _ => panic!("root not action"),
        };
        let bet_child_id = root.children[1]; // Bet(1/2) branch
        let facing_node = match tree.get(bet_child_id).unwrap() {
            Node::Action(n) => n,
            _ => panic!("expected action node"),
        };
        assert_eq!(facing_node.player, Player::Ip);
        let fold_child_id = facing_node.children[0]; // Fold
        match tree.get(fold_child_id).unwrap() {
            Node::Terminal(t) => {
                assert_eq!(t.outcome, TerminalOutcome::Fold { winner: Player::Oop });
            }
            _ => panic!("expected terminal"),
        }
    }

    #[test]
    fn test_build_river_pot_after_call_is_correct() {
        // pot=100, bet=half(50) → pot_after_call = 200
        let config = config_with_sizes(vec![BetSize::half_pot()]);
        let tree = GameTree::build_river(&config);
        let root = match tree.root() {
            Node::Action(n) => n,
            _ => panic!(),
        };
        let facing_id = root.children[1];
        let facing = match tree.get(facing_id).unwrap() {
            Node::Action(n) => n,
            _ => panic!(),
        };
        let call_id = facing.children[1];
        match tree.get(call_id).unwrap() {
            Node::Terminal(t) => {
                assert_eq!(t.outcome, TerminalOutcome::Showdown);
                assert_eq!(t.pot, 200); // 100 + 50 + 50
                assert!(t.runout_river.is_none()); // river tree — no runout card
            }
            _ => panic!("expected terminal"),
        }
    }

    // ── GameTree::build_turn ──────────────────────────────────────────────────

    fn turn_config() -> SolverConfig {
        use crate::play::board::Board;
        use std::str::FromStr;
        SolverConfig::new(
            Combos::default(),
            Combos::default(),
            Board::from_str("2h 3d 4c 5s 6h").unwrap(),
            500,
            100,
        )
        .with_bet_sizings(BetSizings::uniform(vec![BetSize::half_pot()]))
    }

    #[test]
    fn test_build_turn_root_is_oop_action() {
        match GameTree::build_turn(&turn_config()).root() {
            Node::Action(n) => assert_eq!(n.player, Player::Oop),
            other => panic!("expected Action node, got {other:?}"),
        }
    }

    #[test]
    fn test_build_turn_root_id_is_zero() {
        assert_eq!(GameTree::build_turn(&turn_config()).root_id(), NodeId::new(0));
    }

    #[test]
    fn test_build_turn_has_chance_nodes() {
        // A turn tree with ≥1 bet size must have at least one chance node
        // (one per showdown continuation on the turn street).
        let tree = GameTree::build_turn(&turn_config());
        assert!(tree.count_chance_nodes() > 0);
    }

    #[test]
    fn test_build_river_has_no_chance_nodes() {
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert_eq!(tree.count_chance_nodes(), 0);
    }

    #[test]
    fn test_build_turn_chance_node_has_48_children() {
        // 52 cards - 4 known board cards (2h 3d 4c 5s) = 48 runout candidates.
        let tree = GameTree::build_turn(&turn_config());
        // Scan via the public len()/get() interface.
        let mut chance_counts: Vec<usize> = Vec::new();
        for i in 0..tree.len() {
            if let Some(Node::Chance(c)) = tree.get(NodeId::new(i)) {
                chance_counts.push(c.children.len());
            }
        }
        assert_ne!(chance_counts, [] as [usize; 0]);
        for count in chance_counts {
            assert_eq!(count, 48, "each chance node should have 48 runout children");
        }
    }

    #[test]
    fn test_build_turn_showdown_terminals_have_runout_river() {
        // Every showdown terminal under a chance node must carry a runout card.
        let tree = GameTree::build_turn(&turn_config());
        for i in 0..tree.len() {
            if let Some(Node::Terminal(t)) = tree.get(NodeId::new(i))
                && t.outcome == TerminalOutcome::Showdown
            {
                assert!(
                    t.runout_river.is_some(),
                    "showdown terminal in a turn tree must have runout_river set"
                );
            }
        }
    }

    #[test]
    fn test_build_turn_fold_terminals_have_no_runout_river() {
        // Fold terminals do not need a runout card — the hand ended before the river.
        let tree = GameTree::build_turn(&turn_config());
        for i in 0..tree.len() {
            if let Some(Node::Terminal(t)) = tree.get(NodeId::new(i))
                && matches!(t.outcome, TerminalOutcome::Fold { .. })
            {
                assert!(t.runout_river.is_none(), "fold terminal should not have a runout card");
            }
        }
    }

    // ── DEFECT_029: a fold terminal holds the pot before the uncalled bet ────

    /// Checks every `[Fold, Call]` node whose call child is a showdown terminal.
    /// The facing node's pot is `pot + bet` and the call pot is `pot + 2·bet`,
    /// so the pot before the bet is `2·facing − call`.
    fn assert_fold_pots_exclude_the_uncalled_bet(tree: &GameTree) -> usize {
        let mut checked = 0;
        for i in 0..tree.len() {
            let Some(Node::Action(facing)) = tree.get(NodeId::new(i)) else {
                continue;
            };
            if facing.actions != vec![Action::Fold, Action::Call] {
                continue;
            }
            let (Some(Node::Terminal(fold)), Some(Node::Terminal(call))) =
                (tree.get(facing.children[0]), tree.get(facing.children[1]))
            else {
                continue;
            };
            assert_eq!(fold.pot, 2 * facing.pot - call.pot, "fold terminal under {facing:?}");
            checked += 1;
        }
        checked
    }

    #[test]
    fn river_fold_terminal_holds_the_pot_before_the_uncalled_bet() {
        // pot 100, bet 50: the folder gives up 100, and the 50 goes back.
        let tree = GameTree::build_river(&config_with_sizes(vec![BetSize::half_pot()]));
        assert_eq!(assert_fold_pots_exclude_the_uncalled_bet(&tree), 2);
    }

    #[test]
    fn turn_tree_river_fold_terminals_hold_the_pot_before_the_uncalled_bet() {
        let tree = GameTree::build_turn(&turn_config());
        assert!(assert_fold_pots_exclude_the_uncalled_bet(&tree) > 0);
    }

    // ── DEFECT_045: the tree is capped by the effective stack ────────────────

    struct StackProbe;

    impl StackProbe {
        const SIZES: [fn() -> BetSize; 4] = [BetSize::third_pot, BetSize::half_pot, BetSize::pot, BetSize::two_pot];

        fn config(effective_stack: u64, pot: u64, sizes: Vec<BetSize>) -> SolverConfig {
            SolverConfig::new(
                Combos::default(),
                Combos::default(),
                Board::from_str("2h 3d 4c 5s 6h").unwrap(),
                effective_stack,
                pot,
            )
            .with_bet_sizings(BetSizings::uniform(sizes))
        }

        fn action(tree: &GameTree, id: NodeId) -> &ActionNode {
            match tree.get(id) {
                Some(Node::Action(node)) => node,
                other => panic!("expected an action node at {id}, got {other:?}"),
            }
        }

        fn terminal(tree: &GameTree, id: NodeId) -> &TerminalNode {
            match tree.get(id) {
                Some(Node::Terminal(node)) => node,
                other => panic!("expected a terminal node at {id}, got {other:?}"),
            }
        }

        fn max_terminal_pot(tree: &GameTree) -> u64 {
            (0..tree.len())
                .filter_map(|i| match tree.get(NodeId::new(i)) {
                    Some(Node::Terminal(node)) => Some(node.pot),
                    _ => None,
                })
                .max()
                .unwrap_or(0)
        }
    }

    use std::str::FromStr;

    #[test]
    fn build_river_caps_a_bet_at_the_effective_stack() {
        let tree = GameTree::build_river(&StackProbe::config(100, 500, vec![BetSize::two_pot()]));
        let root = StackProbe::action(&tree, tree.root_id());
        let facing = StackProbe::action(&tree, root.children[1]);
        assert_eq!(facing.pot, 600);
        assert_eq!(StackProbe::terminal(&tree, facing.children[1]).pot, 700);
    }

    #[test]
    fn build_river_merges_sizes_that_cap_to_the_same_all_in() {
        let tree = GameTree::build_river(&StackProbe::config(100, 500, vec![BetSize::pot(), BetSize::two_pot()]));
        let root = StackProbe::action(&tree, tree.root_id());
        assert_eq!(root.actions, vec![Action::Check, Action::Bet(BetSize::pot())]);
    }

    #[test]
    fn build_river_drops_a_bet_that_rounds_to_zero() {
        let tree = GameTree::build_river(&StackProbe::config(100, 2, vec![BetSize::third_pot()]));
        let root = StackProbe::action(&tree, tree.root_id());
        assert_eq!(root.actions, vec![Action::Check]);
    }

    #[test]
    fn build_river_with_no_stack_only_checks() {
        let tree = GameTree::build_river(&StackProbe::config(0, 100, vec![BetSize::pot()]));
        assert_eq!(tree.count_terminals(), 1);
    }

    #[test]
    fn build_turn_takes_turn_money_out_of_the_river_stack() {
        let tree = GameTree::build_turn(&StackProbe::config(100, 100, vec![BetSize::pot()]));
        let root = StackProbe::action(&tree, tree.root_id());
        let facing = StackProbe::action(&tree, root.children[1]);
        let Some(Node::Chance(chance)) = tree.get(facing.children[1]) else {
            panic!("expected a chance node after the turn call");
        };
        for &(_, river_root) in &chance.children {
            let river = StackProbe::action(&tree, river_root);
            assert_eq!(river.actions, vec![Action::Check], "both players are all-in");
        }
    }

    #[test]
    fn no_terminal_pot_exceeds_starting_pot_plus_twice_the_stack() {
        let sizes: Vec<BetSize> = StackProbe::SIZES.iter().map(|size| size()).collect();
        for (stack, pot) in [(100, 500), (100, 100), (1, 2), (900, 200), (1, 1), (0, 100), (250, 100)] {
            let config = StackProbe::config(stack, pot, sizes.clone());
            for tree in [GameTree::build_river(&config), GameTree::build_turn(&config)] {
                assert!(
                    StackProbe::max_terminal_pot(&tree) <= pot + 2 * stack,
                    "stack {stack}, pot {pot}: terminal pot {}",
                    StackProbe::max_terminal_pot(&tree)
                );
            }
        }
    }

    // ── One raise on the river ───────────────────────────────────────────────

    struct RaiseProbe;

    impl RaiseProbe {
        /// A half-pot tree with the raise, and pot 1,000.
        fn tree(stack: u64, all_in: bool) -> GameTree {
            let config = StackProbe::config(stack, 1_000, vec![BetSize::half_pot()]);
            let sizings = config.bet_sizings.clone().with_all_in(all_in).with_river_raise(true);
            GameTree::build_river(&config.with_bet_sizings(sizings))
        }

        /// IP facing the first listed bet.
        fn facing_bet(tree: &GameTree) -> &ActionNode {
            let root = StackProbe::action(tree, tree.root_id());
            StackProbe::action(tree, root.children[1])
        }
    }

    #[test]
    fn a_raise_is_a_part_of_the_pot_after_the_call() {
        let tree = RaiseProbe::tree(10_000, false);
        let bet = RaiseProbe::facing_bet(&tree);
        assert_eq!((bet.player, bet.pot), (Player::Ip, 1_500));
        assert_eq!(
            bet.actions,
            [Action::Fold, Action::Call, Action::Raise(BetSize::half_pot())]
        );
        // The pot after a call of 500 is 2,000, so the raise is 1,000 more.
        let raise = StackProbe::action(&tree, bet.children[2]);
        assert_eq!((raise.player, raise.pot), (Player::Oop, 3_000));
        // One raise, and no more.
        assert_eq!(raise.actions, [Action::Fold, Action::Call]);
        let fold = StackProbe::terminal(&tree, raise.children[0]);
        assert_eq!(fold.outcome, TerminalOutcome::Fold { winner: Player::Ip });
        // The bet was called, and the uncalled raise goes back.
        assert_eq!(fold.pot, 2_000);
        let call = StackProbe::terminal(&tree, raise.children[1]);
        assert_eq!((call.outcome, call.pot), (TerminalOutcome::Showdown, 4_000));
    }

    #[test]
    fn oop_can_raise_after_a_check() {
        let tree = RaiseProbe::tree(10_000, false);
        let root = StackProbe::action(&tree, tree.root_id());
        let checked = StackProbe::action(&tree, root.children[0]);
        let bet = StackProbe::action(&tree, checked.children[1]);
        assert_eq!((bet.player, bet.actions.len()), (Player::Oop, 3));
        assert_eq!(StackProbe::action(&tree, bet.children[2]).player, Player::Ip);
    }

    #[test]
    fn a_raise_is_capped_at_the_chips_left() {
        let tree = RaiseProbe::tree(700, false);
        let bet = RaiseProbe::facing_bet(&tree);
        assert_eq!(StackProbe::action(&tree, bet.children[2]).pot, 2_200);
        assert_eq!(StackProbe::max_terminal_pot(&tree), 1_000 + 2 * 700);
        // A bet of the whole stack leaves nothing to raise with.
        let tree = RaiseProbe::tree(500, true);
        assert_eq!(RaiseProbe::facing_bet(&tree).actions, [Action::Fold, Action::Call]);
    }

    #[test]
    fn an_all_in_raise_is_offered_once() {
        let half = Action::Raise(BetSize::half_pot());
        let tree = RaiseProbe::tree(3_000, true);
        let bet = RaiseProbe::facing_bet(&tree);
        assert_eq!(bet.actions, [Action::Fold, Action::Call, half, Action::AllIn]);
        assert_eq!(StackProbe::action(&tree, bet.children[3]).pot, 2_000 + 2_500);
        // The half-pot raise caps to the same all-in.
        let tree = RaiseProbe::tree(600, true);
        assert_eq!(
            RaiseProbe::facing_bet(&tree).actions,
            [Action::Fold, Action::Call, half]
        );
    }

    #[test]
    fn a_turn_tree_raises_on_the_river_only() {
        let config = StackProbe::config(10_000, 1_000, vec![BetSize::half_pot()]);
        let plain = GameTree::build_turn(&config);
        let sizings = config.bet_sizings.clone().with_river_raise(true);
        let tree = GameTree::build_turn(&config.with_bet_sizings(sizings));
        // On the turn: fold or call.
        let bet = RaiseProbe::facing_bet(&tree);
        assert_eq!(bet.actions, [Action::Fold, Action::Call]);
        // Three ways to the river, 48 cards, two bets each, three nodes a raise.
        assert_eq!(tree.len() - plain.len(), 3 * 48 * 2 * 3);
        let Some(Node::Chance(chance)) = tree.get(bet.children[1]) else {
            panic!("expected a chance node");
        };
        let river = StackProbe::action(&tree, chance.children[0].1);
        let bet = StackProbe::action(&tree, river.children[1]);
        assert_eq!(bet.actions.len(), 3);
        let raise = StackProbe::action(&tree, bet.children[2]);
        assert_eq!(StackProbe::terminal(&tree, raise.children[0]).runout_river, None);
        let call = StackProbe::terminal(&tree, raise.children[1]);
        assert_eq!((call.pot, call.runout_river), (8_000, Some(chance.children[0].0)));
    }
}
