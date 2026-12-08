//! The two leaves over a counted result: `tally.passed` and `tally.consensus` (feature `condition`).
//!
//! Pattern: Specification (leaves of the contract's Composite), built by a Factory Method in a Registry. The leaves read
//! ONLY the `about.tally.` facts that [`facts`] makes from a [`Tally`](crate::Tally), never the bus: this library stores
//! nothing. A count that is not closed, or no facts, is `Open`; closed without a winner is `No` (`Open` while answers are
//! held back).

mod facts;
mod leaf;
mod makers;

pub use facts::facts;
pub use makers::register;
