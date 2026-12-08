//! Lots: drawing without putting back.
//!
//! Pattern: Strategy.
//!
//! The key of a candidate is SHA-256(seed ‖ `0x00` ‖ id), all 32 bytes. The candidates are ordered by key, lowest first
//! (byte by byte, the same as the order of the hex text); the lots are the first `n`.

use super::strategy::{LotOrder, hash, sorted};
use crate::{Error, Keyed, Result};

/// Strategy for the word `lot`: every candidate at most once, `n` at most the number of candidates.
pub struct Lot;

impl Keyed for Lot {
    fn key(&self) -> &'static str {
        "lot"
    }
}

impl LotOrder for Lot {
    fn order(&self, seed: &[u8], candidates: &[String], n: usize) -> Result<Vec<String>> {
        let mut order = sorted(seed, candidates)?;
        if n > order.len() {
            return Err(Error::InvalidLot("more lots than candidates".into()));
        }
        order.sort_by_cached_key(|id| hash(seed, 0x00, id.as_bytes()));
        Ok(order.into_iter().take(n).cloned().collect())
    }
}
