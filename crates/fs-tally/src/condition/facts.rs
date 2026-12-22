//! What a leaf is asked about: one counted result as `about.tally.` facts, and the reading of them.
//!
//! Pattern: Value Object – the names stand only in this file.

use std::collections::{BTreeMap, BTreeSet};

use fs_kernel_interfaces::module::Value;

use crate::{Ballot, Tally};

const BALLOTS: &str = "about.tally.ballots";
const HELD_BACK: &str = "about.tally.held-back";
const WINNER: &str = "about.tally.winner.";
/// How many choices are tied at the cut line, `0` = no tie; each of them is also named by one [`AT_CUT`] fact.
const TIED: &str = "about.tally.tied";
const AT_CUT: &str = "about.tally.at-cut.";
const PLACES_LEFT: &str = "about.tally.places-left";
const CLOSED: &str = "about.tally.closed";

/// The facts of one result, for `ConditionSpec::about`. `ballots` are those the tally was counted from, `held_back`
/// the number of answers that exist and are not among them; with `held_back > 0` the tally has to come from
/// [`evaluate_with_held_back`](crate::evaluate_with_held_back). `closed` says that no further ballot may come: the
/// library knows no clock, the caller says it.
///
/// Per winner the fact says how many counted ballots are FOR it. Only a single choice and an approval say that by
/// themselves; for a ranking or scores the text is empty (not countable). Of a tie the facts say which winners are at
/// the cut line and how many places are left for them.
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
    let at_cut: BTreeSet<&String> = tally.tie.iter().flat_map(|t| &t.choices).collect();
    let places_left = tally.tie.as_ref().map_or(0, |t| t.places);
    let mut out = vec![
        Value::new(BALLOTS, &counted.len().to_string()),
        Value::new(HELD_BACK, &held_back.to_string()),
        Value::new(TIED, &at_cut.len().to_string()),
        Value::new(PLACES_LEFT, &places_left.to_string()),
        Value::new(CLOSED, &closed.to_string()),
    ];
    out.extend(
        winners
            .into_iter()
            .map(|(id, text)| Value::new(&format!("{WINNER}{id}"), &text)),
    );
    out.extend(
        at_cut
            .into_iter()
            .map(|id| Value::new(&format!("{AT_CUT}{id}"), "")),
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
    /// The winners tied at the cut line, empty = no tie.
    pub at_cut: BTreeSet<String>,
    pub closed: bool,
    /// Winner -> ballots for it, `None` = not countable.
    pub winners: BTreeMap<String, Option<usize>>,
}

impl Counted {
    /// `None` = the facts are missing, unreadable or contradict each other (one winner count above `ballots` spoils them
    /// all; so does a tie that does not name as many winners as it counts, or leaves no fewer places): the leaf then
    /// knows nothing.
    pub(super) fn read(about: &BTreeMap<String, String>) -> Option<Self> {
        let number = |name| about.get(name)?.parse::<usize>().ok();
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
        let at_cut: BTreeSet<String> = about
            .keys()
            .filter_map(|name| name.strip_prefix(AT_CUT))
            .map(str::to_owned)
            .collect();
        let (tied, places_left) = (number(TIED)?, number(PLACES_LEFT)?);
        let fits = if tied == 0 {
            places_left == 0
        } else {
            (1..tied).contains(&places_left)
        };
        if !fits || at_cut.len() != tied || !at_cut.iter().all(|id| winners.contains_key(id)) {
            return None;
        }
        Some(Self {
            ballots,
            held_back: number(HELD_BACK)?,
            at_cut,
            closed: about.get(CLOSED)?.parse().ok()?,
            winners,
        })
    }
}
