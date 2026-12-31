//! Generates `data/csv/shus/distinct_masked_shus.csv`: one matchup from each group
//! of suit twins, always the highest one, so each run gives the same file.
//!
//! Run with:
//! ```sh
//! cargo run --release --features csv --example export_distinct_shus
//! ```

use pkcore::Shifty;
use pkcore::arrays::matchups::sorted_heads_up::{SORTED_HEADS_UP_UNIQUE, SortedHeadsUp};
use pkcore::util::csv::DISTINCT_SHUS_CSV_PATH;
use std::collections::HashSet;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let distinct: HashSet<SortedHeadsUp> = SORTED_HEADS_UP_UNIQUE
        .iter()
        .filter(|shu| shu.shifts().iter().max() == Some(shu))
        .copied()
        .collect();

    println!("Writing {} matchups to {DISTINCT_SHUS_CSV_PATH}", distinct.len());
    SortedHeadsUp::generate_csv(DISTINCT_SHUS_CSV_PATH, distinct)
}
