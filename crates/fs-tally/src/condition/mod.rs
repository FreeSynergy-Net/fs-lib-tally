//! The two leaves over a counted result: `tally.passed` and `tally.consensus` (feature `condition`).
//!
//! Pattern: Specification (leaves of the contract's Composite), built by a Factory Method in a Registry. The leaves read
//! ONLY the `about.tally.` facts that [`facts`] makes from a [`Tally`](crate::Tally), never the bus: this library stores
//! nothing. No winner, or no facts, is `Open`.

mod facts;
mod leaf;
mod makers;

pub use facts::facts;
pub use makers::register;
