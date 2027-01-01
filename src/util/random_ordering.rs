extern crate core;
use rand::prelude::*;
use std::cmp::Ordering;

/// From: <https://github.com/bluss/indexmap/issues/171#issuecomment-786429977>
/// TODO: Craft better randomizer
///
/// # Domain
///
/// - **Role:** cohesive mechanism
pub struct RandomOrdering(Ordering);

#[allow(clippy::from_over_into)]
impl Into<Ordering> for RandomOrdering {
    fn into(self) -> Ordering {
        self.0
    }
}

impl Distribution<RandomOrdering> for rand::distr::StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> RandomOrdering {
        RandomOrdering(match rng.random_range(0..3) {
            0 => Ordering::Less,
            1 => Ordering::Equal,
            _ => Ordering::Greater,
        })
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod util__random_ordering_tests {
    use super::*;
    use rand::rngs::SmallRng;
    use std::collections::HashSet;

    #[test]
    fn sample_gives_every_ordering() {
        let mut rng = SmallRng::seed_from_u64(1);
        let seen: HashSet<Ordering> = (0..100).map(|_| rng.random::<RandomOrdering>().into()).collect();
        assert_eq!(3, seen.len());
    }
}
