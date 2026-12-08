//! The trait of a draw, its registry and what every kind shares.
//!
//! Pattern: Strategy in a Registry – one implementation per kind of draw, found by its word.

use sha2::{Digest, Sha256};

use super::{Chance, Lot};
use crate::{Error, Keyed, Registry, Result};

/// The version word of the rule, for the record of a draw. A change of any encoding is a new word.
pub const RULE: &str = "draw.sha256.v1";

/// Pattern: Strategy in a Registry – one kind of draw, found by its word ([`Keyed::key`]).
pub trait Draw: Keyed + Send + Sync {
    /// Draws `n` times from `candidates` with `seed`; the result is in the order drawn.
    ///
    /// # Errors
    /// [`Error::NoChoices`] without candidates, [`Error::InvalidDraw`] for an empty seed, a candidate listed twice or
    /// an `n` the kind cannot give.
    fn draw(&self, seed: &[u8], candidates: &[String], n: usize) -> Result<Vec<String>>;
}

/// The draws under their words: `lot` (without putting back) and `chance` (with putting back).
///
/// # Panics
/// Only if the two had the same word; the tests build the registry.
#[must_use]
pub fn draws() -> Registry<dyn Draw> {
    let own: [Box<dyn Draw>; 2] = [Box::new(Lot), Box::new(Chance)];
    let mut registry = Registry::new();
    for draw in own {
        registry
            .register(draw)
            .expect("the words of the library's draws are distinct");
    }
    registry
}

/// The candidates sorted by id, after the checks every draw shares.
pub(super) fn sorted<'a>(seed: &[u8], candidates: &'a [String]) -> Result<Vec<&'a String>> {
    if seed.is_empty() {
        return Err(Error::InvalidDraw("the seed is empty".into()));
    }
    if candidates.is_empty() {
        return Err(Error::NoChoices);
    }
    let mut out: Vec<&String> = candidates.iter().collect();
    out.sort_unstable();
    if out.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(Error::InvalidDraw("a candidate is listed twice".into()));
    }
    Ok(out)
}

/// SHA-256(seed ‖ kind ‖ tail).
pub(super) fn hash(seed: &[u8], kind: u8, tail: &[u8]) -> [u8; 32] {
    Sha256::new()
        .chain_update(seed)
        .chain_update([kind])
        .chain_update(tail)
        .finalize()
        .into()
}
