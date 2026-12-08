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
    /// The tie at the cut line, `None` where every winner has a place of its own (also under consent,
    /// where each choice without an objection passes on its own). A winner that is not in the tie has passed.
    pub tie: Option<Tie>,
}

/// The winners at the cut line that are more than the places left there: none of them has passed.
/// A lot order over a result takes [`choices`](Self::choices) for [`places`](Self::places), never all winners.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Tie {
    /// The tied choice ids, some or all of the winners.
    pub choices: Vec<String>,
    /// The places left for them: at least one, fewer than `choices`.
    pub places: usize,
}

impl Tie {
    /// `choices` share `places` places.
    #[must_use]
    pub fn new(choices: Vec<String>, places: usize) -> Self {
        Self { choices, places }
    }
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
    ///
    /// More than one winner is a tie of all of them: [`new`](Self::new) assumes one place. A method that
    /// offers more places sets [`tie`](Self::tie) itself.
    #[must_use]
    pub fn new(winners: Vec<String>, options: Vec<OptionResult>, note: impl Into<String>) -> Self {
        Self {
            tie: (winners.len() > 1).then(|| Tie::new(winners.clone(), 1)),
            winners,
            options,
            note: note.into(),
        }
    }

    /// Says that all winners share one place ([`tie`](Self::tie)), whatever their number.
    #[must_use]
    pub fn with_tie(mut self) -> Self {
        self.tie = Some(Tie::new(self.winners.clone(), 1));
        self
    }
}
