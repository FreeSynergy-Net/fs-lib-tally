//! Lot orders that every participant can check (feature `lots`), rule word [`RULE`].
//!
//! Pattern: Strategy in a Registry – each kind of lot order is one object behind [`LotOrder`], found by its word.
//!
//! No random source is in here: the chance comes in as the argument `seed`. The same seed and candidates give the same
//! result on every machine. For a tied result the candidates are [`Tie::choices`](crate::Tie::choices) and `n` is
//! [`Tie::places`](crate::Tie::places): winners above the cut line have passed and are not drawn again. The encodings of
//! `lot.sha256.v1`, so that it can be redone with `sha256sum`:
//!
//! - The seed is taken as raw bytes (not as hex text), without a length in front.
//! - A candidate id is its UTF-8 bytes, without a terminator; "sorted by id" is the order of these bytes.
//! - The order in which the caller lists the candidates does not matter.
//! - The two kinds are kept apart by one byte after the seed: `0x00` for `lot` ([`Lot`]), `0x01` for `chance`
//!   ([`Chance`]).
//! - The rule word is for the record only; it is not part of what is hashed.

mod chance;
mod lot;
mod strategy;

pub use chance::Chance;
pub use lot::Lot;
pub use strategy::{LotOrder, RULE, lot_orders};
