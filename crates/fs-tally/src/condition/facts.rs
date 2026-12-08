//! What a leaf is asked about: one counted result as `about.tally.` facts, and the reading of them.
//!
//! Pattern: Value Object – the names stand only in this file.

use std::collections::BTreeMap;

use fs_interfaces::module::Value;

use crate::{Ballot, Tally};

const BALLOTS: &str = "about.tally.ballots";
const HELD_BACK: &str = "about.tally.held-back";
const WINNER: &str = "about.tally.winner.";
const TIED: &str = "about.tally.tied";
const CLOSED: &str = "about.tally.closed";

/// The facts of one result, for `ConditionSpec::about`. `ballots` are those the tally was counted from, `held_back`
/// the number of answers that exist and are not among them; with `held_back > 0` the tally has to come from
/// [`evaluate_with_held_back`](crate::evaluate_with_held_back). `closed` says that no further ballot may come: the
/// library knows no clock, the caller says it.
///
/// Per winner the fact says how many counted ballots are FOR it. Only a single choice and an approval say that by
/// themselves; for a ranking or scores the text is empty (not countable).
#[must_use]
pub fn facts(tally: &Tally, ballots: &[Ballot], held_back: usize, closed: bool) -> Vec<Value> {
    // A ballot without content is not counted, as in `evaluate`.
    let counted: Vec<&Ballot> = ballots.iter().filter(|b| !b.is_empty()).collect();
    let mut winners = BTreeMap::new();
    for winner in &tally.winners {
        let in_favour = counted
            .iter()
            .map(|b| is_for(b, winner).map(usize::from))
            .sum::<Option<usize>>();
        winners.insert(winner, in_favour.map(|n| n.to_string()).unwrap_or_default());
    }
    let mut out = vec![
        Value::new(BALLOTS, &counted.len().to_string()),
        Value::new(HELD_BACK, &held_back.to_string()),
        Value::new(TIED, &tally.tied.to_string()),
        Value::new(CLOSED, &closed.to_string()),
    ];
    out.extend(
        winners
            .into_iter()
            .map(|(id, text)| Value::new(&format!("{WINNER}{id}"), &text)),
    );
    out
}

/// Whether the ballot is for `choice`; `None` where the gesture alone does not say (what a rank or a number means is
/// the method's matter). One closed set, matched in this one place.
fn is_for(ballot: &Ballot, choice: &str) -> Option<bool> {
    match ballot {
        Ballot::Single(c) => Some(c == choice),
        Ballot::Multiple(l) => Some(l.iter().any(|c| c == choice)),
        Ballot::Ranking(_) | Ballot::Scores(_) => None,
    }
}

/// The result as a leaf reads it.
pub(super) struct Counted {
    pub ballots: usize,
    pub held_back: usize,
    pub tied: bool,
    pub closed: bool,
    /// Winner -> ballots for it, `None` = not countable.
    pub winners: BTreeMap<String, Option<usize>>,
}

impl Counted {
    /// `None` = the facts are missing or unreadable (one winner count above `ballots` spoils them all): the leaf then
    /// knows nothing.
    pub(super) fn read(about: &BTreeMap<String, String>) -> Option<Self> {
        let number = |name| about.get(name)?.parse::<usize>().ok();
        let word = |name| about.get(name)?.parse::<bool>().ok();
        let ballots = number(BALLOTS)?;
        let mut winners = BTreeMap::new();
        for (name, text) in about {
            let Some(id) = name.strip_prefix(WINNER) else {
                continue;
            };
            let in_favour = if text.is_empty() {
                None
            } else {
                Some(text.parse().ok().filter(|n| *n <= ballots)?)
            };
            winners.insert(id.to_owned(), in_favour);
        }
        Some(Self {
            ballots,
            held_back: number(HELD_BACK)?,
            tied: word(TIED)?,
            closed: word(CLOSED)?,
            winners,
        })
    }
}
