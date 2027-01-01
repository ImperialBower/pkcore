use crate::analysis::hand_rank::HandRankValue;
use crate::analysis::store::db::sqlite::Sqlable;
use crate::arrays::HandRanker;
use crate::arrays::five::Five;
use crate::arrays::seven::Seven;
use crate::bard::Bard;
use crate::card::Card;
use crate::cards::Cards;
use crate::{PKError, Pile};
use csv::WriterBuilder;
use rusqlite::{Connection, named_params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Read, Write};

/// Loads the Binary Card Map from a file; see [`SevenFiveBCM::load_rank_map`].
///
/// # Errors
///
/// Returns [`PKError::BcmUnavailable`] if the file cannot be opened or decoded.
///
/// # Examples
///
/// ```
/// # #![allow(deprecated)]
/// use pkcore::analysis::store::bcm::binary_card_map::load_bc_rank_map;
/// use pkcore::prelude::PKError;
///
/// let result = load_bc_rank_map("nonexistent/bcm.zst");
/// assert!(matches!(result, Err(PKError::BcmUnavailable)));
/// ```
#[deprecated(since = "0.16.0", note = "use `SevenFiveBCM::load_rank_map`")]
pub fn load_bc_rank_map(path: &str) -> Result<HashMap<Bard, FiveBCM>, PKError> {
    SevenFiveBCM::load_rank_map(path)
}

/// Lazily-loaded Binary Card Map, or `None` when the backing data is absent.
///
/// Loaded once on first access from [`SevenFiveBCM::get_filepath`]. Prefer the
/// [`SevenFiveBCM::rank_map`] accessor, which surfaces a [`PKError::BcmUnavailable`]
/// rather than exposing the `Option` directly. Absence is logged, never panicked.
pub static BC_RANK_HASHMAP: std::sync::LazyLock<Option<HashMap<Bard, FiveBCM>>> =
    std::sync::LazyLock::new(|| SevenFiveBCM::load_rank_map(&SevenFiveBCM::get_filepath()).ok());

/// Returns the process-wide Binary Card Map; see [`SevenFiveBCM::rank_map`].
///
/// # Errors
///
/// Returns [`PKError::BcmUnavailable`] if the BCM data file could not be loaded.
///
/// # Examples
///
/// `no_run`: the first call decodes the full ~403 MB `generated/bcm.zst`.
///
/// ```no_run
/// # #![allow(deprecated)]
/// use pkcore::analysis::store::bcm::binary_card_map::bc_rank_hashmap;
///
/// match bc_rank_hashmap() {
///     Ok(map) => { let _ = map.len(); }
///     Err(e) => { let _ = e; }
/// }
/// ```
#[deprecated(since = "0.16.0", note = "use `SevenFiveBCM::rank_map`")]
pub fn bc_rank_hashmap() -> Result<&'static HashMap<Bard, FiveBCM>, PKError> {
    SevenFiveBCM::rank_map()
}

/// A best five-card hand, as a `Bard`, and its rank value.
///
/// # Domain
///
/// - **Role:** value object
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FiveBCM {
    pub bc: Bard,
    pub rank: HandRankValue,
}

impl FiveBCM {
    #[must_use]
    pub fn new(bc: Bard, rank: HandRankValue) -> FiveBCM {
        FiveBCM { bc, rank }
    }
}

impl From<SevenFiveBCM> for FiveBCM {
    fn from(bcm: SevenFiveBCM) -> Self {
        FiveBCM::new(bcm.best, bcm.rank)
    }
}

/// Way of easily storing `Card` `HandRanks` using bitflags.
///
/// ## From inside the struct, now refactored
///
/// Now that we got it working with an example, let's codify it inside of our struct. We'll
/// use this to write some unit tests validating that our sqlite work. It's always better to
/// have your work codified into automated unit tests so that your CI server will scream if
/// you start breaking things. _Back in the olden times, we would have these things called
/// manual regression tests, where armies of talented QA engineers would painstakingly verify
/// that us stupid coders didn't break something with all our messing about. Now, thanks
/// to unit testing we get all that for free, and they can focus on exploratory testing, we're
/// all the really fun bugs are. If they're busy doing the simple things, they won't have time
/// for the really creative destruction that QA engineers excel at. It's taken companies a very
/// long time to realize that they just can't hire enough people to test every possible
/// combination of things given how complex our systems are growing._
///
/// # Domain
///
/// - **Role:** value object
///
/// # Errors
///
/// Throws an error if rusqlite isn't able to create the table.
///
/// This code is all moving to the `SQLable` trait.
/// ```txt
/// pub fn sqlite_create_table(conn: &Connection) -> rusqlite::Result<usize> {
///     conn.execute(
///         "create table if not exists bcm (
///         bc integer primary key,
///         best integer not null,
///         rank integer not null
///      )",
///         [],
///     )
/// }
/// ```
///
/// ```txt
/// pub fn sqlite_insert_bcm(conn: &Connection, bcm: &BinaryCardMap) -> rusqlite::Result<usize> {
///     let mut stmt =
///         conn.prepare("INSERT INTO bcm (bc, best, rank) VALUES (:bc, :best, :rank)")?;
///     stmt.execute(named_params! {
///         ":bc": bcm.bc.as_u64(),
///         ":best": bcm.best.as_u64(),
///         ":rank": u64::from(bcm.rank)
///     })
/// }
///
/// pub fn sqlite_select_bcm(conn: &Connection, bc: &Bard) -> Option<BinaryCardMap> {
///     let mut stmt = conn
///         .prepare("SELECT bc, best, rank FROM bcm WHERE bc=:bc")
///         .ok()?;
///
///     let mut rows = stmt
///         .query_map(named_params! {":bc": bc.as_u64()}, |row| {
///             let bc: u64 = row.get(0)?;
///             let best: u64 = row.get(1)?;
///             let rank: u16 = row.get(2)?;
///
///             let bcm = BinaryCardMap {
///                 bc: Bard::from(bc),
///                 best: Bard::from(best),
///                 rank,
///             };
///             Ok(bcm)
///         })
///         .ok()?;
///
///     let result = rows.next().ok_or(rusqlite::Error::InvalidQuery).ok()?;
///     let bcm = result.ok()?;
///
///     Some(bcm)
/// }
/// ```
/// TODO: Implement display trait.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
pub struct SevenFiveBCM {
    pub bc: Bard,
    pub best: Bard,
    pub rank: HandRankValue,
}

impl SevenFiveBCM {
    /// Default path for the zstd-compressed binary BCM file (~300–600 MB).
    /// Override with the `PKCORE_75BCM_PATH` environment variable.
    pub const DEFAULT_PKCORE_75BCM_PATH: &'static str = "generated/bcm.zst";

    /// Default path for the legacy CSV BCM file (~5 GB).
    /// Override with the `PKCORE_75BCM_CSV_PATH` environment variable.
    pub const DEFAULT_PKCORE_75BCM_CSV_PATH: &'static str = "generated/bcm.csv";

    /// Returns the path to the binary BCM file, using `PKCORE_75BCM_PATH` if set.
    #[must_use]
    pub fn get_filepath() -> String {
        std::env::var("PKCORE_75BCM_PATH").unwrap_or_else(|_| SevenFiveBCM::DEFAULT_PKCORE_75BCM_PATH.to_string())
    }

    /// Returns the path to the legacy CSV BCM file, using `PKCORE_75BCM_CSV_PATH` if set.
    #[must_use]
    pub fn get_csv_filepath() -> String {
        std::env::var("PKCORE_75BCM_CSV_PATH")
            .unwrap_or_else(|_| SevenFiveBCM::DEFAULT_PKCORE_75BCM_CSV_PATH.to_string())
    }

    /// Loads the Binary Card Map from a zstd-compressed binary file of 18-byte
    /// records: 8 bytes bc (u64 LE) + 8 bytes best (u64 LE) + 2 bytes rank (u16 LE).
    ///
    /// This code is brutal, heavy, and wonderful. It is an optimization that makes things much slower
    /// in the short term, and MUCH faster in the long term. Eventually, we will want containers that
    /// have all this stuff loaded for bear. We're not there yet.
    ///
    /// This is the pure, testable core behind [`BC_RANK_HASHMAP`]: it takes an
    /// explicit `path` so callers (and tests) can exercise the missing-data branch
    /// deterministically, independent of the process-wide lazy cache.
    ///
    /// # Errors
    ///
    /// Returns [`PKError::BcmUnavailable`] if the file cannot be opened or the zstd
    /// stream cannot be decoded or stops in the middle of a record — most commonly because `generated/bcm.zst` is
    /// self-generated data absent from a published-crate install.
    ///
    /// # Examples
    ///
    /// ```
    /// use pkcore::analysis::store::bcm::binary_card_map::SevenFiveBCM;
    /// use pkcore::prelude::PKError;
    ///
    /// // A path with no BCM file reports the absence instead of panicking.
    /// let result = SevenFiveBCM::load_rank_map("nonexistent/bcm.zst");
    /// assert!(matches!(result, Err(PKError::BcmUnavailable)));
    /// ```
    pub fn load_rank_map(path: &str) -> Result<HashMap<Bard, FiveBCM>, PKError> {
        let file = File::open(path).map_err(|e| {
            log::error!("BCM file unavailable at {path}: {e}");
            PKError::BcmUnavailable
        })?;
        let decoder = zstd::stream::read::Decoder::new(file).map_err(|e| {
            log::error!("BCM zstd decode failed for {path}: {e}");
            PKError::BcmUnavailable
        })?;
        let damaged = |e: std::io::Error| {
            log::error!("BCM file {path} is damaged: {e}");
            PKError::BcmUnavailable
        };
        let mut reader = BufReader::new(decoder);

        let mut m = HashMap::new();
        let mut buf = [0u8; 18];
        // The file must end between two records. Any other end is a damaged file.
        while !reader.fill_buf().map_err(damaged)?.is_empty() {
            reader.read_exact(&mut buf).map_err(damaged)?;
            let (mut lo, mut hi) = ([0u8; 8], [0u8; 8]);
            lo.copy_from_slice(&buf[0..8]);
            hi.copy_from_slice(&buf[8..16]);
            let bc = Bard::from(u64::from_le_bytes(lo));
            let best = Bard::from(u64::from_le_bytes(hi));
            let rank = u16::from_le_bytes([buf[16], buf[17]]);
            m.insert(bc, FiveBCM::new(best, rank));
        }
        Ok(m)
    }

    /// Returns the process-wide Binary Card Map, loading it once on first call.
    ///
    /// This is the honest entry point for BCM-backed APIs: on a published-crate
    /// install (where `generated/bcm.zst` is absent) it returns an error instead of
    /// panicking.
    ///
    /// # Errors
    ///
    /// Returns [`PKError::BcmUnavailable`] if the BCM data file could not be loaded
    /// (see [`SevenFiveBCM::load_rank_map`]).
    ///
    /// # Examples
    ///
    /// `no_run`: the first call forces the `LazyLock` to decode the full ~403 MB
    /// `generated/bcm.zst` (all C(52,7) entries), which is far too slow for a test.
    /// The example is compiled for correctness but not executed.
    ///
    /// ```no_run
    /// use pkcore::analysis::store::bcm::binary_card_map::SevenFiveBCM;
    ///
    /// // Returns the loaded map, or Err(BcmUnavailable) on a published-crate
    /// // install where the self-generated data file is absent — never panics.
    /// match SevenFiveBCM::rank_map() {
    ///     Ok(map) => { let _ = map.len(); }
    ///     Err(e) => { let _ = e; }
    /// }
    /// ```
    pub fn rank_map() -> Result<&'static HashMap<Bard, FiveBCM>, PKError> {
        BC_RANK_HASHMAP.as_ref().ok_or(PKError::BcmUnavailable)
    }

    /// Generates a zstd-compressed binary BCM file at `path`.
    ///
    /// Each record is 18 bytes: 8 bytes `bc` (u64 LE) + 8 bytes `best` (u64 LE) +
    /// 2 bytes `rank` (u16 LE). The resulting file is typically ~300–600 MB, compared
    /// to ~5 GB for the equivalent CSV.
    ///
    /// # Errors
    ///
    /// Returns an error if the file cannot be created or if card combinations are invalid.
    pub fn generate_bin(path: &str) -> Result<(), Box<dyn Error>> {
        let file = File::create(path)?;
        let mut encoder = zstd::stream::write::Encoder::new(BufWriter::new(file), 0)?;

        let deck = Cards::deck();

        for b in deck.combinations(5) {
            if let Ok(bcm) = SevenFiveBCM::try_from(b) {
                encoder.write_all(&bcm.bc.as_u64().to_le_bytes())?;
                encoder.write_all(&bcm.best.as_u64().to_le_bytes())?;
                encoder.write_all(&bcm.rank.to_le_bytes())?;
            }
        }

        for b in deck.combinations(7) {
            if let Ok(bcm) = SevenFiveBCM::try_from(b) {
                encoder.write_all(&bcm.bc.as_u64().to_le_bytes())?;
                encoder.write_all(&bcm.best.as_u64().to_le_bytes())?;
                encoder.write_all(&bcm.rank.to_le_bytes())?;
            }
        }

        encoder.finish()?;
        Ok(())
    }

    /// Generates a CSV BCM file at `path` (~5 GB).
    ///
    /// Prefer [`SevenFiveBCM::generate_bin`] for a much smaller zstd-compressed output.
    ///
    /// # Errors
    ///
    /// Trips if the Card combinations are off, which shouldn't be possible.
    pub fn generate_csv(path: &str) -> Result<(), Box<dyn Error>> {
        let mut wtr = WriterBuilder::new().has_headers(true).from_path(path)?;

        let deck = Cards::deck();

        for b in deck.combinations(5) {
            if let Ok(bcm) = SevenFiveBCM::try_from(b) {
                wtr.serialize(bcm)?;
            }
        }

        for b in deck.combinations(7) {
            if let Ok(bcm) = SevenFiveBCM::try_from(b) {
                wtr.serialize(bcm)?;
            }
        }

        wtr.flush()?;

        Ok(())
    }
}

impl Sqlable<SevenFiveBCM, Bard> for SevenFiveBCM {
    fn create_table(conn: &Connection) -> rusqlite::Result<usize> {
        conn.execute(
            "create table if not exists bcm (
            bc integer primary key,
            best integer not null,
            rank integer not null
         )",
            [],
        )
    }

    fn exists(conn: &Connection, record: &Bard) -> bool {
        SevenFiveBCM::select(conn, record).is_some()
    }

    fn insert(conn: &Connection, bcm: &SevenFiveBCM) -> rusqlite::Result<bool> {
        let mut stmt = conn.prepare("INSERT OR IGNORE INTO bcm (bc, best, rank) VALUES (:bc, :best, :rank)")?;
        let inserted = stmt.execute(named_params! {
            ":bc": bcm.bc.as_u64(),
            ":best": bcm.best.as_u64(),
            ":rank": u64::from(bcm.rank)
        })?;
        Ok(inserted == 1)
    }

    /// Inserts each record in turn and returns how many were written. A
    /// failure at record `n` leaves records `0..n` written, the same as
    /// looping over [`Sqlable::insert`] by hand.
    fn insert_many(conn: &Connection, records: Vec<&SevenFiveBCM>) -> rusqlite::Result<usize> {
        let mut inserted = 0;
        for record in records {
            if SevenFiveBCM::insert(conn, record)? {
                inserted += 1;
            }
        }
        Ok(inserted)
    }

    fn select(conn: &Connection, bc: &Bard) -> Option<SevenFiveBCM> {
        let mut stmt = conn.prepare("SELECT bc, best, rank FROM bcm WHERE bc=:bc").ok()?;

        let bcm = stmt
            .query_row(named_params! {":bc": bc.as_u64()}, |row| {
                let bc: u64 = row.get(0)?;
                let best: u64 = row.get(1)?;
                let rank: u16 = row.get(2)?;

                let bcm = SevenFiveBCM {
                    bc: Bard::from(bc),
                    best: Bard::from(best),
                    rank,
                };
                Ok(bcm)
            })
            .ok()?;

        Some(bcm)
    }

    /// Every row in the table. The production BCM table holds every
    /// seven-card combination, so on a real store this is a very large
    /// `Vec`; prefer [`Sqlable::select`] for a single key. Returns an empty
    /// `Vec` if the statement cannot be prepared or run.
    fn select_all(conn: &Connection) -> Vec<SevenFiveBCM> {
        let Ok(mut stmt) = conn.prepare("SELECT bc, best, rank FROM bcm") else {
            return Vec::new();
        };
        let Ok(mut rows) = stmt.query(()) else {
            return Vec::new();
        };

        let mut all = Vec::new();
        while let Ok(Some(row)) = rows.next() {
            let bc: u64 = row.get(0).unwrap_or_default();
            let best: u64 = row.get(1).unwrap_or_default();
            let rank: u16 = row.get(2).unwrap_or_default();
            all.push(SevenFiveBCM {
                bc: Bard::from(bc),
                best: Bard::from(best),
                rank,
            });
        }
        all
    }
}

impl TryFrom<Five> for SevenFiveBCM {
    type Error = PKError;

    fn try_from(five: Five) -> Result<Self, Self::Error> {
        let bard = five.bard();
        let rank = five.hand_rank().value;
        let bcm = SevenFiveBCM {
            bc: bard,
            best: bard,
            rank,
        };
        Ok(bcm)
    }
}

impl TryFrom<Seven> for SevenFiveBCM {
    type Error = PKError;

    fn try_from(seven: Seven) -> Result<Self, Self::Error> {
        let (rank, five) = seven.hand_rank_value_and_hand();
        let bcm = SevenFiveBCM {
            bc: seven.bard(),
            best: five.bard(),
            rank,
        };
        Ok(bcm)
    }
}

impl TryFrom<Vec<Card>> for SevenFiveBCM {
    type Error = PKError;

    fn try_from(v: Vec<Card>) -> Result<Self, Self::Error> {
        match v.len() {
            5 => Ok(SevenFiveBCM::try_from(Five::try_from(v)?)?),
            7 => Ok(SevenFiveBCM::try_from(Seven::try_from(v)?)?),
            // DEFECT_023: anything other than a 5- or 7-card hand is an error.
            // This arm used to return `Ok(Self::default())`, handing the caller
            // an all-zero record from a fallible constructor.
            _ => Err(PKError::InvalidCardCount),
        }
    }
}

#[cfg(test)]
#[allow(non_snake_case)]
mod analysis__store__bcm__binary_card_map_tests {
    use super::*;
    use crate::analysis::store::db::sqlite::Connect;
    use crate::util::data::TestData;
    use std::str::FromStr;

    /// Published-crate honesty gate: with no BCM data present, the loader must
    /// return `Err(BcmUnavailable)` — never panic. A bogus path exercises the
    /// missing-data branch deterministically, regardless of whether this machine
    /// has generated the real ~403 MB `generated/bcm.zst`.
    #[test]
    fn load_rank_map__missing_file_is_err() {
        assert!(matches!(
            SevenFiveBCM::load_rank_map("nonexistent/definitely-not-here.zst"),
            Err(PKError::BcmUnavailable)
        ));
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_load_bc_rank_map_matches_the_method() {
        assert!(matches!(
            load_bc_rank_map("nonexistent/definitely-not-here.zst"),
            Err(PKError::BcmUnavailable)
        ));
    }

    // NOTE: `SevenFiveBCM::rank_map()` (and its deprecated `bc_rank_hashmap()`
    // wrapper) is deliberately NOT unit-tested. Any access to
    // the `BC_RANK_HASHMAP` static forces the `LazyLock` to decode the full
    // ~403 MB `generated/bcm.zst` on machines where it exists (400s+, past the
    // nextest timeout), and on CI where it is absent the accessor's `ok_or`
    // wrapper is trivial. Coverage lives in `load_rank_map__missing_file_is_err`
    // (the pure, path-injectable core) instead; the accessor carries a `no_run`
    // doctest.

    /// `DEFECT_023`: a vector that is neither 5 nor 7 cards used to return
    /// `Ok(SevenFiveBCM::default())` — a plausible-looking all-zero record —
    /// from a fallible constructor.
    #[test]
    fn try_from__vec__wrong_card_count_is_an_error() {
        let three = vec![
            Card::from_str("A♠").unwrap(),
            Card::from_str("K♠").unwrap(),
            Card::from_str("Q♠").unwrap(),
        ];

        assert_eq!(Err(PKError::InvalidCardCount), SevenFiveBCM::try_from(three));
        assert_eq!(
            Err(PKError::InvalidCardCount),
            SevenFiveBCM::try_from(Vec::<Card>::new())
        );
    }

    #[test]
    fn try_from__five() {
        let five = Five::from_str("A♠ K♠ Q♠ J♠ T♠").unwrap();

        let sut = SevenFiveBCM::try_from(five).unwrap();

        assert_eq!(sut.rank, 1);
        assert_eq!(sut.bc, Bard(4_362_862_139_015_168));
        assert_eq!(sut.best, Bard(4_362_862_139_015_168));
    }

    #[test]
    fn try_from__seven() {
        let seven = Seven::from_str("A♠ K♠ Q♠ J♠ T♠ 9♠ 8♠").unwrap();
        let five = Five::from_str("A♠ K♠ Q♠ J♠ T♠").unwrap();

        let sut = SevenFiveBCM::try_from(seven).unwrap();

        assert_eq!(sut.rank, 1);
        assert_eq!(seven.cards(), Cards::from(sut.bc));
        assert_eq!(five.cards(), Cards::from(sut.best));
        assert_eq!(sut.bc, Bard(4_468_415_255_281_664));
        assert_eq!(sut.best, Bard(4_362_862_139_015_168));
    }

    /// This test actually surprises me.
    #[test]
    fn from_five__default() {
        let bcm = SevenFiveBCM::try_from(Five::default());
        assert!(bcm.is_ok());
        assert_eq!(SevenFiveBCM::default(), bcm.unwrap());
    }

    /// I'm just going to throw everything into one unit test for now. Yes, I am being lazy,
    /// but as the Larry Wall, the inventor of Perl says, laziness is a virtue in a programmer.
    #[test]
    fn sqlite() {
        let conn = Connect::in_memory_connection().unwrap().connection;
        SevenFiveBCM::create_table(&conn).unwrap();
        SevenFiveBCM::insert(&conn, &TestData::spades_royal_flush_bcm()).unwrap();

        assert!(SevenFiveBCM::select(&conn, &TestData::spades_royal_flush_bcm().bc).is_some());
        assert!(SevenFiveBCM::select(&conn, &TestData::spades_king_high_flush_bcm().bc).is_none());
    }

    fn bcm_conn() -> Connection {
        let conn = Connect::in_memory_connection().unwrap().connection;
        SevenFiveBCM::create_table(&conn).unwrap();
        conn
    }

    #[test]
    fn sqlable__exists() {
        let conn = bcm_conn();
        let royal = TestData::spades_royal_flush_bcm();

        assert!(!SevenFiveBCM::exists(&conn, &royal.bc));
        SevenFiveBCM::insert(&conn, &royal).unwrap();
        assert!(SevenFiveBCM::exists(&conn, &royal.bc));
    }

    #[test]
    fn sqlable__insert_many() {
        let conn = bcm_conn();
        let royal = TestData::spades_royal_flush_bcm();
        let king = TestData::spades_king_high_flush_bcm();

        assert_eq!(2, SevenFiveBCM::insert_many(&conn, vec![&royal, &king]).unwrap());
        assert!(SevenFiveBCM::exists(&conn, &royal.bc));
        assert!(SevenFiveBCM::exists(&conn, &king.bc));
    }

    #[test]
    fn sqlable__select_all() {
        let conn = bcm_conn();
        let royal = TestData::spades_royal_flush_bcm();
        let king = TestData::spades_king_high_flush_bcm();
        SevenFiveBCM::insert_many(&conn, vec![&royal, &king]).unwrap();

        let all = SevenFiveBCM::select_all(&conn);

        assert_eq!(2, all.len());
        assert!(all.contains(&royal));
        assert!(all.contains(&king));
    }

    #[test]
    fn sqlable__select_all__empty_table() {
        assert!(SevenFiveBCM::select_all(&bcm_conn()).is_empty());
    }

    /// A file that stops early must not load as a smaller map.
    #[test]
    fn load_rank_map__cut_off_file_is_err() {
        let path = std::env::temp_dir().join(format!("pkcore_bcm_{}.zst", std::process::id()));
        let load = |bytes: &[u8]| {
            std::fs::write(&path, bytes).unwrap();
            SevenFiveBCM::load_rank_map(path.to_str().unwrap()).map(|map| map.len())
        };
        let records: Vec<u8> = (0u8..36).collect();
        let whole = zstd::stream::encode_all(records.as_slice(), 0).unwrap();
        let half_record = zstd::stream::encode_all(&records[..23], 0).unwrap();

        assert_eq!(Ok(2), load(&whole));
        assert_eq!(Err(PKError::BcmUnavailable), load(&half_record));
        assert_eq!(Err(PKError::BcmUnavailable), load(&whole[..whole.len() - 4]));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn insert__twice_is_not_an_error() {
        let conn = Connection::open_in_memory().unwrap();
        SevenFiveBCM::create_table(&conn).unwrap();
        let bcm = SevenFiveBCM::try_from(Cards::from_str("A♠ K♠ Q♠ J♠ T♠").unwrap().to_vec()).unwrap();

        assert_eq!(Ok(true), SevenFiveBCM::insert(&conn, &bcm));
        assert_eq!(Ok(false), SevenFiveBCM::insert(&conn, &bcm));
        assert_eq!(Ok(0), SevenFiveBCM::insert_many(&conn, vec![&bcm]));
    }
}
