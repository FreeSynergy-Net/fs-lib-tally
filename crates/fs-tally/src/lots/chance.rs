//! Chance: drawing with putting back.
//!
//! Pattern: Strategy.
//!
//! With `m` candidates sorted by id (positions `0..m`), a counter `k` starts at `0`. For each `k` the number
//! `x` = SHA-256(seed ‖ `0x01` ‖ `k`) is taken, `k` written as 8 bytes big-endian, the 32 bytes of the hash read as one
//! unsigned big-endian number. If `x >= 2^256 - (2^256 mod m)` it is thrown away (it would favour the low positions),
//! else it is the next pick: position `x mod m`. In both cases `k` goes up by one; this ends with `n` picks.

use super::strategy::{LotOrder, hash, sorted};
use crate::{Keyed, Result};

/// Strategy for the word `chance`: every pick is from all candidates, `n` is free.
pub struct Chance;

impl Keyed for Chance {
    fn key(&self) -> &'static str {
        "chance"
    }
}

impl LotOrder for Chance {
    fn order(&self, seed: &[u8], candidates: &[String], n: usize) -> Result<Vec<String>> {
        let ids = sorted(seed, candidates)?;
        Ok((0_u64..)
            .filter_map(|k| position(&hash(seed, 0x01, &k.to_be_bytes()), ids.len()))
            .take(n)
            .map(|i| ids[i].clone())
            .collect())
    }
}

/// `x mod m` for the 256-bit big-endian number `x`, or `None` where `x` lies in the incomplete last block of `m`.
/// `m` is not 0.
#[allow(clippy::cast_possible_truncation)] // every value kept is below `m`, which is a `usize`
fn position(x: &[u8; 32], m: usize) -> Option<usize> {
    let m = m as u128;
    let rest = x
        .iter()
        .fold(0, |r, byte| (r * 256 + u128::from(*byte)) % m);
    // 2^256 mod m; the highest number kept is 2^256 - 1 minus this, which is its bitwise NOT.
    let over = (0..32).fold(1 % m, |r, _| r * 256 % m);
    let mut highest = [0_u8; 32];
    highest[16..].copy_from_slice(&over.to_be_bytes());
    let highest = highest.map(|byte| !byte);
    (*x <= highest).then_some(rest as usize)
}

#[cfg(test)]
mod tests {
    use super::position;

    #[test]
    fn the_incomplete_last_block_is_thrown_away() {
        let max = [0xff_u8; 32];
        let below = |n: u8| {
            let mut x = max;
            x[31] -= n;
            x
        };
        // 2^256 mod 3 = 1: only the highest number is too much.
        assert_eq!(position(&max, 3), None);
        assert_eq!(position(&below(1), 3), Some(2));
        // 2^256 mod 7 = 2.
        assert_eq!(position(&below(0), 7), None);
        assert_eq!(position(&below(1), 7), None);
        assert_eq!(position(&below(2), 7), Some(6));
        // A power of two divides 2^256: nothing is thrown away.
        assert_eq!(position(&max, 8), Some(7));
        assert_eq!(position(&max, 1), Some(0));
        // The whole number counts, not only its end.
        let mut high = [0_u8; 32];
        high[0] = 1;
        // 2^248 mod 7 = 4 (2^3 = 1 mod 7, 248 = 3 * 82 + 2).
        assert_eq!(position(&high, 7), Some(4));
    }
}
