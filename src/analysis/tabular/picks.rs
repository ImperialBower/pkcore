//! The random choices of the sampling solvers. A test can make them instead.

use rand::RngExt;
use rand::rngs::SmallRng;

#[cfg(test)]
use crate::analysis::tabular::cfr::Cfr;
#[cfg(test)]
use crate::analysis::tabular::info_table::InfoNode;
#[cfg(test)]
use crate::games::extensive::ExtensiveGame;

pub(super) trait Picks {
    /// One position, given the odds of each. Never one with odds of 0.
    fn pick(&mut self, odds: impl Iterator<Item = f64>) -> usize;
}

impl Picks for SmallRng {
    fn pick(&mut self, odds: impl Iterator<Item = f64>) -> usize {
        let mut left: f64 = self.random();
        let mut last = 0;
        for (position, odd) in odds.enumerate() {
            if odd > 0.0 {
                if left < odd {
                    return position;
                }
                left -= odd;
                last = position;
            }
        }
        // Rounding can leave a crumb. The last possible branch takes it.
        last
    }
}

/// Makes every possible list of picks in turn, one list per walk.
#[cfg(test)]
#[derive(Clone, Debug, Default)]
pub(super) struct Script {
    /// The picks of this walk, each with the positions still to try.
    picks: Vec<(usize, Vec<usize>)>,
    at: usize,
    /// The odds of the picks made so far in this walk.
    pub(super) odds: f64,
}

#[cfg(test)]
impl Script {
    /// Calls `walk` once for each possible list of picks. The odds of all the
    /// lists must add up to 1.
    pub(super) fn every(mut walk: impl FnMut(&mut Script)) -> usize {
        let mut script = Script::default();
        let (mut lists, mut total) = (0, 0.0);
        loop {
            script.at = 0;
            script.odds = 1.0;
            walk(&mut script);
            assert_eq!(script.at, script.picks.len());
            lists += 1;
            total += script.odds;
            loop {
                let Some((_, mut left)) = script.picks.pop() else {
                    assert!((total - 1.0_f64).abs() < 1e-9, "{total}");
                    return lists;
                };
                if let Some(next) = left.pop() {
                    script.picks.push((next, left));
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
impl Script {
    /// Makes every draw that `walk` can make, from the same `start`. Weights the
    /// regret changes of each walk by its odds. The sum must be one vanilla walk.
    /// Gives back the number of draws.
    pub(super) fn adds_up_to_vanilla<G: ExtensiveGame>(
        game: G,
        start: &[InfoNode],
        updating: usize,
        walk: impl FnMut(&mut Script, &mut [InfoNode]),
    ) -> usize {
        let vanilla = Cfr::vanilla_walk(game, start, updating);
        Self::compare(start, &vanilla, 1.0, |node| &node.regret, walk)
    }

    /// The same for what `player` adds to the average. A walk meets each of
    /// their information sets less often than vanilla does, by `share`.
    pub(super) fn averages_like_vanilla<G: ExtensiveGame>(
        game: G,
        start: &[InfoNode],
        player: usize,
        share: f64,
        walk: impl FnMut(&mut Script, &mut [InfoNode]),
    ) {
        let vanilla = Cfr::vanilla_walk(game, start, player);
        Self::compare(start, &vanilla, share, |node| &node.strategy_sum, walk);
    }

    fn compare(
        start: &[InfoNode],
        vanilla: &[InfoNode],
        share: f64,
        row: fn(&InfoNode) -> &Vec<f64>,
        mut walk: impl FnMut(&mut Script, &mut [InfoNode]),
    ) -> usize {
        let mut sums: Vec<Vec<f64>> = start.iter().map(|node| vec![0.0; row(node).len()]).collect();
        let draws = Script::every(|script| {
            let mut table = start.to_vec();
            walk(script, &mut table);
            for ((sum, node), old) in sums.iter_mut().zip(&table).zip(start) {
                for ((sum, now), then) in sum.iter_mut().zip(row(node)).zip(row(old)) {
                    *sum += script.odds * (now - then);
                }
            }
        });
        let mut largest = 0.0_f64;
        for ((sum, node), old) in sums.iter().zip(vanilla).zip(start) {
            for ((sum, now), then) in sum.iter().zip(row(node)).zip(row(old)) {
                let change = share * (now - then);
                assert!((sum - change).abs() < 1e-12, "{sum} {change}");
                largest = largest.max(change.abs());
            }
        }
        assert!(largest > 1e-3, "nothing changed");
        draws
    }
}

#[cfg(test)]
impl Picks for Script {
    fn pick(&mut self, odds: impl Iterator<Item = f64>) -> usize {
        let odds: Vec<f64> = odds.collect();
        if self.at == self.picks.len() {
            let mut possible: Vec<usize> = (0..odds.len()).filter(|position| odds[*position] > 0.0).collect();
            let first = possible.pop().unwrap();
            self.picks.push((first, possible));
        }
        let position = self.picks[self.at].0;
        self.at += 1;
        self.odds *= odds[position];
        position
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__tabular__picks_tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn pick_follows_the_probabilities() {
        let mut rng = SmallRng::seed_from_u64(1);
        let mut counts = [0_u32; 3];
        for _ in 0..10_000 {
            counts[rng.pick([0.2, 0.0, 0.8].into_iter())] += 1;
        }
        assert_eq!(counts[1], 0);
        assert!((1_800..2_200).contains(&counts[0]), "{counts:?}");
    }

    #[test]
    fn a_script_makes_every_possible_list_once() {
        let mut lists = vec![];
        let count = Script::every(|script| {
            let first = script.pick([0.5, 0.0, 0.5].into_iter());
            // The second pick is only there after the first position.
            let second = (first == 0).then(|| script.pick([0.25, 0.75].into_iter()));
            lists.push((first, second));
        });
        lists.sort_unstable();
        assert_eq!(lists, [(0, Some(0)), (0, Some(1)), (2, None)]);
        assert_eq!(count, 3);
    }
}
