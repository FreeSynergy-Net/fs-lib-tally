//! Errors of the decision methods.
//!
//! Pattern: none (error list) – one variant per refusal; nothing is ever guessed.

/// Why a set of ballots could not be evaluated.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The ballot form does not fit the method.
    #[error("method {method} does not accept a {ballot} ballot")]
    WrongBallot {
        /// Name of the method.
        method: String,
        /// Name of the ballot form.
        ballot: String,
    },
    /// A ballot names a choice id that is not among the choices.
    #[error("a ballot names a choice that is not among the choices")]
    UnknownChoice,
    /// The supermajority threshold is outside 51..=100.
    #[error("invalid threshold {0}: must be 51..=100")]
    InvalidThreshold(i64),
    /// `places` is below one.
    #[error("invalid places {0}: must be at least 1")]
    InvalidPlaces(i64),
    /// The method does not know an argument with this name.
    #[error("unknown argument {0}")]
    UnknownArgument(String),
    /// The method needs an argument that was not given.
    #[error("missing argument {0}")]
    MissingArgument(String),
    /// There are no choices to decide between.
    #[error("no choices")]
    NoChoices,
    /// A ballot is malformed (duplicate choice, score out of range).
    #[error("invalid ballot: {0}")]
    InvalidBallot(String),
    /// No lot order can be made from this input (empty seed, a candidate twice, more lots than candidates).
    #[error("invalid lot order: {0}")]
    InvalidLot(String),
}

/// Result type of this crate.
pub type Result<T> = std::result::Result<T, Error>;
