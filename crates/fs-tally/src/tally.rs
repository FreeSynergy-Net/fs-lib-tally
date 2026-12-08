//! Result types of an evaluation.
//!
//! Pattern: Value objects (plain data, no behaviour).

/// The result of one choice.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct OptionResult {
    /// Choice id.
    pub choice: String,
    /// The method's number for this choice (votes, sum, wins, ...).
    pub value: f64,
    /// Rank, 1 is best; equal results share a rank (1, 1, 3).
    pub rank: u16,
}

/// The outcome of evaluating ballots under one method.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Tally {
    /// Winning choice ids; empty when nothing is decided.
    pub winners: Vec<String>,
    /// Every choice, sorted by rank, then by the order of `choices`.
    pub options: Vec<OptionResult>,
    /// Plain-English explanation when nothing is decided or a tie needs reading.
    pub note: String,
    /// The several `winners` are ONE place shared by a tie, so none of them has won over the others.
    /// `false` where there is one winner, none, or several places that all win (consent).
    pub tied: bool,
}

impl OptionResult {
    /// The result of one choice. `Tally` and `OptionResult` are `#[non_exhaustive]`, so a method
    /// implemented outside this crate builds them with the two `new` functions.
    #[must_use]
    pub fn new(choice: impl Into<String>, value: f64, rank: u16) -> Self {
        Self {
            choice: choice.into(),
            value,
            rank,
        }
    }
}

impl Tally {
    /// The outcome of one evaluation: the winners (empty when nothing is decided), every choice
    /// sorted by rank, and the plain-English note.
    #[must_use]
    pub fn new(winners: Vec<String>, options: Vec<OptionResult>, note: impl Into<String>) -> Self {
        Self {
            winners,
            options,
            note: note.into(),
            tied: false,
        }
    }

    /// Says that the winners share one place ([`tied`](Self::tied)). A method that lists all tied
    /// choices as winners has to call this.
    #[must_use]
    pub fn with_tie(mut self) -> Self {
        self.tied = true;
        self
    }
}
