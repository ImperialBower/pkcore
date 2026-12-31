//! Counts every heads-up preflop matchup again and compares it with the chart.
//!
//! It uses no pkcore code, on purpose: a fault in the library cannot hide here
//! too. It has its own hand ranker, which is first checked against the known
//! number of hands of each kind. See `docs/defects/RCA_072_preflop_chart_wrong_rows.md`.
//!
//! Run it each time the chart changes (it needs `--release`):
//! ```sh
//! make audit-hups                 # generated/hups.bin and generated/hups.db
//! make audit-hups OLD=before.db   # and: were only wrong rows changed?
//! cargo run --release --features store --example audit_hups -- some.db
//! ```
//!
//! It exits with an error if a row is wrong, missing or there two times.

use rusqlite::{Connection, OpenFlags};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::ops::Range;
use std::path::Path;
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// A card is a number: `suit * 13 + rank`, where rank 0 is a deuce. It is also the
/// card's bit in the chart files.
type Card = usize;
type Hand = (Card, Card);
/// Wins of the first hand, wins of the second hand, ties.
type Odds = [u64; 3];
/// The odds for each (higher hand, lower hand), as the chart files name them.
type Chart = HashMap<Key, Odds>;
/// The higher hand and the lower hand, each as the bits of its two cards.
type Key = (u64, u64);
type Row = (Key, Odds);

const MATCHUPS: usize = 812_175;
/// Matchups that stay different when the suits change places.
const CLASSES: usize = 47_008;
/// Boards for one matchup: 48 cards, take 5.
const BOARDS: u64 = 1_712_304;

/// The hand ranker. A higher value is a better hand.
struct Ranker;

impl Ranker {
    /// Number of 5-card and 7-card hands of each kind, from high card to straight
    /// flush. These are published numbers, not numbers from this program.
    const FIVE_CARD_HANDS: [u64; 9] = [1_302_540, 1_098_240, 123_552, 54_912, 10_200, 5_108, 3_744, 624, 40];
    const SEVEN_CARD_HANDS: [u64; 9] = [
        23_294_460, 58_627_800, 31_433_400, 6_461_620, 6_180_020, 4_047_644, 3_473_184, 224_848, 41_584,
    ];

    /// Ranks five to seven cards, given as one 13-bit rank mask for each suit.
    fn value(suits: [u32; 4]) -> u32 {
        let [a, b, c, d] = suits;
        let any = a | b | c | d;

        // With seven cards, a flush leaves no room for four of a kind or a full house.
        if let Some(flush) = suits.into_iter().find(|suit| suit.count_ones() >= 5) {
            return match Self::straight(flush) {
                0 => Self::pack(5, 0, Self::top(flush, 5)),
                high => Self::pack(8, high, 0),
            };
        }

        let four = a & b & c & d;
        if four != 0 {
            return Self::pack(7, four, Self::top(any & !four, 1));
        }
        let trips = Self::top((a & b & (c | d)) | (c & d & (a | b)), 1);
        let pairs = ((a & b) | (c & d) | ((a | b) & (c | d))) & !trips;
        if trips != 0 && pairs != 0 {
            return Self::pack(6, trips, Self::top(pairs, 1));
        }
        let straight = Self::straight(any);
        if straight != 0 {
            return Self::pack(4, straight, 0);
        }
        if trips != 0 {
            return Self::pack(3, trips, Self::top(any & !trips, 2));
        }
        let pairs = Self::top(pairs, 2);
        match pairs.count_ones() {
            2 => Self::pack(2, pairs, Self::top(any & !pairs, 1)),
            1 => Self::pack(1, pairs, Self::top(any & !pairs, 3)),
            _ => Self::pack(0, 0, Self::top(any, 5)),
        }
    }

    fn pack(kind: u32, main: u32, kickers: u32) -> u32 {
        kind << 26 | main << 13 | kickers
    }

    fn kind(value: u32) -> usize {
        (value >> 26) as usize
    }

    /// The highest `count` ranks in the mask.
    fn top(mut ranks: u32, count: u32) -> u32 {
        while ranks.count_ones() > count {
            ranks &= ranks - 1;
        }
        ranks
    }

    /// The high card of the best straight, or 0. The ace is also below the deuce.
    fn straight(ranks: u32) -> u32 {
        let low_ace = ranks << 1 | ranks >> 12;
        let runs = low_ace & low_ace << 1 & low_ace << 2 & low_ace << 3 & low_ace << 4;
        Self::top(runs, 1) >> 1
    }

    fn add(mut suits: [u32; 4], card: Card) -> [u32; 4] {
        suits[card / 13] |= 1 << (card % 13);
        suits
    }

    /// Counts the kinds of all hands with `more` cards from `cards` added to `suits`.
    fn census(suits: [u32; 4], cards: Range<Card>, more: usize, kinds: &mut [u64; 9]) {
        if more == 0 {
            kinds[Self::kind(Self::value(suits))] += 1;
            return;
        }
        for card in cards.clone() {
            Self::census(Self::add(suits, card), card + 1..cards.end, more - 1, kinds);
        }
    }

    fn is_right() -> bool {
        let sum = |size: usize| {
            Pool::run(
                52,
                || [0u64; 9],
                |first, kinds: &mut [u64; 9]| {
                    Self::census(Self::add([0; 4], first), first + 1..52, size - 1, kinds);
                },
            )
            .into_iter()
            .fold([0u64; 9], |all, one| std::array::from_fn(|kind| all[kind] + one[kind]))
        };
        sum(5) == Self::FIVE_CARD_HANDS && sum(7) == Self::SEVEN_CARD_HANDS
    }
}

struct Pool;

impl Pool {
    /// Gives the jobs `0..jobs` to all cores but one. Returns the state of each worker.
    fn run<S: Send>(jobs: usize, start: impl Fn() -> S + Sync, work: impl Fn(usize, &mut S) + Sync) -> Vec<S> {
        let next = AtomicUsize::new(0);
        let workers = thread::available_parallelism().map_or(1, |cores| cores.get().saturating_sub(1).max(1));
        let worker = || {
            let mut state = start();
            loop {
                let job = next.fetch_add(1, Ordering::Relaxed);
                if job >= jobs {
                    return state;
                }
                work(job, &mut state);
            }
        };
        thread::scope(|scope| {
            let handles: Vec<_> = (0..workers).map(|_| scope.spawn(worker)).collect();
            handles
                .into_iter()
                .map(|handle| handle.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic)))
                .collect()
        })
    }
}

/// The right odds for all matchups.
struct Exact {
    chart: Chart,
    classes: HashMap<Key, usize>,
}

impl Exact {
    fn hands() -> Vec<Hand> {
        (0..52)
            .flat_map(|low| (low + 1..52).map(move |high| (low, high)))
            .collect()
    }

    fn suit_orders() -> Vec<[usize; 4]> {
        (0..256)
            .map(|n| [n / 64, n / 16 % 4, n / 4 % 4, n % 4])
            .filter(|order| order.iter().collect::<HashSet<_>>().len() == 4)
            .collect()
    }

    /// The same key for each matchup that is equal after a change of suits. True if
    /// the hands changed places.
    fn class(first: Hand, second: Hand, orders: &[[usize; 4]]) -> ((Hand, Hand), bool) {
        let change = |hand: Hand, order: &[usize; 4]| {
            let card = |card: Card| order[card / 13] * 13 + card % 13;
            let (one, two) = (card(hand.0), card(hand.1));
            (one.min(two), one.max(two))
        };
        orders
            .iter()
            .flat_map(|order| {
                let (one, two) = (change(first, order), change(second, order));
                [((one, two), false), ((two, one), true)]
            })
            .fold(((first, second), false), Ord::min)
    }

    /// The chart puts the hand with the best top card first: by rank, then by suit.
    /// The second card decides if needed.
    fn chart_key(first: Hand, second: Hand) -> (Key, bool) {
        let order = |hand: Hand| {
            let card = |card: Card| (card % 13, card / 13);
            let (one, two) = (card(hand.0), card(hand.1));
            (one.max(two), one.min(two))
        };
        let bits = |hand: Hand| 1u64 << hand.0 | 1u64 << hand.1;
        if order(first) > order(second) {
            ((bits(first), bits(second)), false)
        } else {
            ((bits(second), bits(first)), true)
        }
    }

    fn swap(odds: Odds, swapped: bool) -> Odds {
        if swapped { [odds[1], odds[0], odds[2]] } else { odds }
    }

    /// Plays all 2,598,960 boards against one matchup from each class.
    fn tally(matchups: &[(usize, usize)], hands: &[Hand]) -> Vec<Odds> {
        let starts: Vec<Hand> = Self::hands().into_iter().filter(|start| start.1 < 49).collect();
        let start = || (vec![[0u32; 3]; matchups.len()], vec![0u32; hands.len()]);

        let parts = Pool::run(starts.len(), start, |job, (tally, values)| {
            let (one, two) = starts[job];
            for three in two + 1..50 {
                for four in three + 1..51 {
                    for five in four + 1..52 {
                        let board = [one, two, three, four, five];
                        let suits = board.into_iter().fold([0; 4], Ranker::add);
                        for (value, hand) in values.iter_mut().zip(hands) {
                            // 0 is a hand that shares a card with the board.
                            *value = if board.contains(&hand.0) || board.contains(&hand.1) {
                                0
                            } else {
                                Ranker::value(Ranker::add(Ranker::add(suits, hand.0), hand.1))
                            };
                        }
                        for (odds, &(first, second)) in tally.iter_mut().zip(matchups) {
                            let (first, second) = (values[first], values[second]);
                            let possible = first != 0 && second != 0;
                            odds[0] += u32::from(possible && (first > second));
                            odds[1] += u32::from(possible && (first < second));
                            odds[2] += u32::from(possible && (first == second));
                        }
                    }
                }
            }
        });

        let mut all = vec![[0u64; 3]; matchups.len()];
        for (part, _) in parts {
            for (sum, odds) in all.iter_mut().zip(part) {
                *sum = std::array::from_fn(|n| sum[n] + u64::from(odds[n]));
            }
        }
        all
    }

    fn count() -> Self {
        let hands = Self::hands();
        let orders = Self::suit_orders();
        let mut found: BTreeMap<(Hand, Hand), usize> = BTreeMap::new();
        let mut matchups = Vec::with_capacity(CLASSES);
        let mut rows = Vec::with_capacity(MATCHUPS);

        for (one, &first) in hands.iter().enumerate() {
            for (two, &second) in hands.iter().enumerate().skip(one + 1) {
                if [second.0, second.1]
                    .iter()
                    .any(|card| *card == first.0 || *card == first.1)
                {
                    continue;
                }
                let (class, swapped) = Self::class(first, second, &orders);
                let id = *found.entry(class).or_insert_with(|| {
                    matchups.push(if swapped { (two, one) } else { (one, two) });
                    matchups.len() - 1
                });
                rows.push((first, second, id, swapped));
            }
        }
        assert_eq!((MATCHUPS, CLASSES), (rows.len(), matchups.len()));

        let tally = Self::tally(&matchups, &hands);
        assert!(tally.iter().all(|odds| odds.iter().sum::<u64>() == BOARDS));

        let mut exact = Exact {
            chart: Chart::with_capacity(MATCHUPS),
            classes: HashMap::with_capacity(MATCHUPS),
        };
        for (first, second, id, swapped) in rows {
            let (key, turned) = Self::chart_key(first, second);
            exact.chart.insert(key, Self::swap(tally[id], swapped != turned));
            exact.classes.insert(key, id);
        }
        exact
    }
}

/// What is wrong in one chart file.
#[derive(Debug, Default, PartialEq)]
struct Report {
    rows: usize,
    wrong: Vec<Key>,
    missing: usize,
    unknown: usize,
    repeated: usize,
}

impl Report {
    fn is_clean(&self) -> bool {
        self.wrong.is_empty() && self.missing + self.unknown + self.repeated == 0
    }

    fn new(exact: &Chart, rows: &[Row]) -> Self {
        let mut seen = HashSet::with_capacity(rows.len());
        let mut report = Report {
            rows: rows.len(),
            ..Report::default()
        };
        for (key, odds) in rows {
            if !seen.insert(*key) {
                report.repeated += 1;
            }
            match exact.get(key) {
                None => report.unknown += 1,
                Some(right) if right != odds => report.wrong.push(*key),
                Some(_) => {}
            }
        }
        report.missing = exact.keys().filter(|key| !seen.contains(key)).count();
        report
    }
}

struct Audit;

impl Audit {
    fn read(path: &str) -> Result<Vec<Row>, Box<dyn Error>> {
        if Self::is_bin(path) {
            let rows: Vec<(u64, u64, u64, u64, u64)> = postcard::from_bytes(&std::fs::read(path)?)?;
            return Ok(rows
                .into_iter()
                .map(|(h, l, wins, losses, ties)| ((h, l), [wins, losses, ties]))
                .collect());
        }
        let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let mut query = conn.prepare("SELECT higher, lower, higher_wins, lower_wins, ties FROM nlh_headsup_result")?;
        let rows = query.query_map([], |row| {
            Ok(((row.get(0)?, row.get(1)?), [row.get(2)?, row.get(3)?, row.get(4)?]))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// FNV-1a, as in the test `chart_is_the_audited_one` in `hup_cache.rs`.
    fn checksum(bytes: &[u8]) -> u64 {
        bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        })
    }

    fn is_bin(path: &str) -> bool {
        Path::new(path).extension().is_some_and(|kind| kind == "bin")
    }

    fn name((higher, lower): Key) -> String {
        let hand = |bits: u64| {
            let mut cards: Vec<Card> = (0..52).filter(|card| bits >> card & 1 == 1).collect();
            cards.sort_by_key(|card| std::cmp::Reverse((card % 13, card / 13)));
            let card = |card: &Card| {
                ["23456789TJQKA", "♣♦♥♠"]
                    .map(|names| names.chars().collect::<Vec<_>>())
                    .iter()
                    .zip([card % 13, card / 13])
                    .map(|(names, n)| names[n])
                    .collect::<String>()
            };
            cards.iter().map(card).collect::<Vec<_>>().join(" ")
        };
        format!("{} - {}", hand(higher), hand(lower))
    }

    fn print(path: &str, exact: &Exact, rows: &[Row]) -> bool {
        let report = Report::new(&exact.chart, rows);
        let classes: HashSet<_> = report.wrong.iter().map(|key| exact.classes[key]).collect();
        println!("{} {path}", if report.is_clean() { "PASS" } else { "FAIL" });
        println!(
            "     rows {}, wrong {} (in {} different matchups), missing {}, unknown {}, repeated {}",
            report.rows,
            report.wrong.len(),
            classes.len(),
            report.missing,
            report.unknown,
            report.repeated
        );
        let odds: Chart = rows.iter().copied().collect();
        for key in report.wrong.iter().take(5) {
            println!(
                "     {}: chart {:?}, right {:?}",
                Self::name(*key),
                odds[key],
                exact.chart[key]
            );
        }
        report.is_clean()
    }

    /// Rows that changed from `old` to `new`, and how many of them were right before.
    fn changes(exact: &Chart, old: &Chart, new: &Chart) -> (usize, usize) {
        let changed: Vec<_> = old.iter().filter(|(key, odds)| new.get(key) != Some(odds)).collect();
        let right = changed
            .iter()
            .filter(|(key, odds)| exact.get(key) == Some(odds))
            .count();
        (changed.len(), right)
    }

    fn run() -> Result<bool, Box<dyn Error>> {
        let mut paths: Vec<String> = std::env::args().skip(1).collect();
        let old = match paths.iter().position(|arg| arg == "--old") {
            Some(at) if at + 1 < paths.len() => paths.drain(at..at + 2).nth(1),
            Some(_) => return Err("--old needs a file".into()),
            None => None,
        };
        if paths.is_empty() {
            paths = vec!["generated/hups.bin".to_string(), "generated/hups.db".to_string()];
        }
        let charts = paths
            .iter()
            .map(|path| Self::read(path))
            .collect::<Result<Vec<_>, _>>()?;
        let before = old.as_deref().map(Self::read).transpose()?;

        if !Ranker::is_right() {
            return Err("the hand ranker of this audit is wrong".into());
        }
        println!("PASS hand ranker: the number of 5-card and 7-card hands of each kind is right");
        println!("     counting {CLASSES} matchups over all boards ...");
        let exact = Exact::count();

        let mut clean = true;
        for (path, rows) in paths.iter().zip(&charts) {
            let right = Self::print(path, &exact, rows);
            if right && Self::is_bin(path) {
                println!(
                    "     checksum {:#018x}, for AUDITED in src/analysis/store/embedded/hup_cache.rs",
                    Self::checksum(&std::fs::read(path)?)
                );
            }
            clean &= right;
        }
        if let (Some(path), Some(before)) = (old, before) {
            let before: Chart = before.into_iter().collect();
            for (new_path, rows) in paths.iter().zip(&charts) {
                let (changed, right) = Self::changes(&exact.chart, &before, &rows.iter().copied().collect());
                clean &= right == 0;
                println!("{} {path} -> {new_path}", if right == 0 { "PASS" } else { "FAIL" });
                println!("     rows changed {changed}, of them right before {right}");
            }
        }
        Ok(clean)
    }
}

fn main() -> ExitCode {
    match Audit::run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("ERROR {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod audit_hups_tests {
    use super::*;

    struct Fixture;

    impl Fixture {
        fn cards(text: &str) -> Vec<Card> {
            text.split(' ')
                .map(|card| {
                    let mut chars = card.chars();
                    let rank = "23456789TJQKA".find(chars.next().unwrap()).unwrap();
                    "cdhs".find(chars.next().unwrap()).unwrap() * 13 + rank
                })
                .collect()
        }

        fn value(text: &str) -> u32 {
            Ranker::value(Self::cards(text).into_iter().fold([0; 4], Ranker::add))
        }
    }

    /// From worst to best. The two hands in a line differ only in a small thing.
    #[test]
    fn value__order() {
        let hands = [
            "7s 5h 4d 3c 2s",
            "As Kh Qd Jc 9s 3h 2d",
            "2s 2h 5d 4c 3s",
            "As Ah Kd Qc 9s 3h 2d",
            "As Ah Kd Qc Ts 3h 2d",
            "3s 3h 2d 2c As",
            "As Ah Kd Kc Qs Qh 2d",
            "2s 2h 2d 4c 3s",
            "As 2h 3d 4c 5s Kh Kd",
            "2s 3h 4d 5c 6s Ah Ad",
            "As Kh Qd Jc Ts 9h 8d",
            "7s 5s 4s 3s 2s Ah Ad",
            "As Ks Qs Js 9s 3s 2s",
            "2s 2h 2d 3c 3s",
            "Ks Kh Kd Qc Qs Qh 2d",
            "2s 2h 2d 2c 3s",
            "As Ah Ad Ac Ks Kh Kd",
            "As 2s 3s 4s 5s Ks Qs",
            "2s 3s 4s 5s 6s As Ah",
            "As Ks Qs Js Ts 9s 8s",
        ];
        for pair in hands.windows(2) {
            assert!(
                Fixture::value(pair[0]) < Fixture::value(pair[1]),
                "{} - {}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn value__ties() {
        assert_eq!(
            Fixture::value("As Kh Qd Jc 9s 3h 2d"),
            Fixture::value("Ac Kd Qh Js 9c 4h 2h")
        );
        assert_eq!(
            Fixture::value("As Ah Kd Kc Qs Jh Jd"),
            Fixture::value("As Ah Kd Kc Qh 3h 3d")
        );
    }

    /// 7,462 is the known number of different 5-card hand values.
    #[test]
    fn value__five_card_hands() {
        let mut values = HashSet::new();
        let mut kinds = [0u64; 9];
        for (one, two) in Exact::hands() {
            for three in two + 1..52 {
                for four in three + 1..52 {
                    for five in four + 1..52 {
                        let value = Ranker::value([one, two, three, four, five].into_iter().fold([0; 4], Ranker::add));
                        kinds[Ranker::kind(value)] += 1;
                        values.insert(value);
                    }
                }
            }
        }
        assert_eq!(Ranker::FIVE_CARD_HANDS, kinds);
        assert_eq!(7_462, values.len());
    }

    /// Seven cards are worth the best five of them. Checks 3,000 hands.
    #[test]
    fn value__seven_is_the_best_five() {
        let mut seed = 1usize;
        for _ in 0..3_000 {
            let mut cards: Vec<Card> = Vec::new();
            while cards.len() < 7 {
                seed = seed * 48_271 % 2_147_483_647;
                if !cards.contains(&(seed % 52)) {
                    cards.push(seed % 52);
                }
            }
            let best = (0u32..128)
                .filter(|pick| pick.count_ones() == 5)
                .map(|pick| {
                    (0..7)
                        .filter(|n| pick >> n & 1 == 1)
                        .fold([0; 4], |suits, n| Ranker::add(suits, cards[n]))
                })
                .map(Ranker::value)
                .max();
            assert_eq!(
                best,
                Some(Ranker::value(cards.iter().copied().fold([0; 4], Ranker::add)))
            );
        }
    }

    #[test]
    fn class__twins_only() {
        let orders = Exact::suit_orders();
        let class = |text: &str| {
            let cards = Fixture::cards(text);
            let hand = |one: Card, two: Card| (one.min(two), one.max(two));
            Exact::class(hand(cards[0], cards[1]), hand(cards[2], cards[3]), &orders)
        };
        let (key, swapped) = class("As 9s Ah 5s");

        assert_eq!(24, orders.len());
        assert_eq!((key, swapped), class("Ac 9c Ad 5c"));
        assert_eq!((key, !swapped), class("Ah 5s As 9s"));
        assert_ne!(key, class("As 5s Ah 9s").0);
    }

    #[test]
    fn report__finds_each_fault() {
        let exact = Chart::from([((8, 1), [3, 2, 1]), ((8, 2), [4, 1, 1]), ((8, 4), [5, 0, 1])]);
        let rows = [
            ((8, 1), [3, 2, 1]),
            ((8, 1), [3, 2, 1]),
            ((8, 2), [1, 4, 1]),
            ((9, 9), [0, 0, 0]),
        ];

        let report = Report::new(&exact, &rows);

        assert_eq!(
            Report {
                rows: 4,
                wrong: vec![(8, 2)],
                missing: 1,
                unknown: 1,
                repeated: 1
            },
            report
        );
        assert!(!report.is_clean());
        assert!(Report::new(&exact, &exact.clone().into_iter().collect::<Vec<_>>()).is_clean());
    }

    #[test]
    fn changes__counts_rows_that_were_right() {
        let exact = Chart::from([((8, 1), [3, 2, 1]), ((8, 2), [4, 1, 1])]);
        let old = Chart::from([((8, 1), [3, 2, 1]), ((8, 2), [1, 4, 1])]);
        let broken = Chart::from([((8, 1), [2, 3, 1]), ((8, 2), [4, 1, 1])]);

        assert_eq!((1, 0), Audit::changes(&exact, &old, &exact));
        assert_eq!((2, 1), Audit::changes(&exact, &old, &broken));
    }

    /// The published FNV-1a value for "a".
    #[test]
    fn checksum() {
        assert_eq!(0xaf63_dc4c_8601_ec8c, Audit::checksum(b"a"));
    }

    #[test]
    fn name() {
        assert_eq!("A♠ 9♠ - A♥ 5♠", Audit::name((1 << 51 | 1 << 46, 1 << 38 | 1 << 42)));
    }
}
