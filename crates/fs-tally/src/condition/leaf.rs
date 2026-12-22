//! The leaf and its two tests.
//!
//! Pattern: Strategy – one [`Leaf`], what is asked of the result is the object [`Test`].

use std::collections::BTreeMap;
use std::future::ready;
use std::marker::PhantomData;

use fs_kernel_interfaces::object::{Answer, Answering, Condition, Dispatch};
use fs_kernel_types::Utc;

use super::facts::Counted;

/// Pattern: Strategy – one question to a CLOSED counted result that has winners.
pub(super) trait Test: 'static {
    const KEY: &'static str;
    fn answer(counted: &Counted, choice: Option<&str>) -> Answer;
    /// Whether a tie at the cut line leaves this question undecided.
    fn waits_for_the_tie(counted: &Counted, _choice: Option<&str>) -> bool {
        !counted.at_cut.is_empty()
    }
}

/// The method named a winner (its own threshold, fixed before the vote); with `choice`, that one, which has passed
/// also beside a tie it is not part of.
pub(super) struct Passed;

impl Test for Passed {
    const KEY: &'static str = "tally.passed";

    fn answer(counted: &Counted, choice: Option<&str>) -> Answer {
        if choice.is_none_or(|c| counted.winners.contains_key(c)) {
            Answer::Yes
        } else {
            Answer::No
        }
    }

    fn waits_for_the_tie(counted: &Counted, choice: Option<&str>) -> bool {
        choice.map_or(!counted.at_cut.is_empty(), |c| counted.at_cut.contains(c))
    }
}

/// A winner (with `choice`, that one) has every COUNTED ballot for it, 100 %. An empty ballot is not counted and so is
/// no voice against.
pub(super) struct Consensus;

impl Test for Consensus {
    const KEY: &'static str = "tally.consensus";

    fn answer(counted: &Counted, choice: Option<&str>) -> Answer {
        counted
            .winners
            .iter()
            .filter(|(id, _)| choice.is_none_or(|c| c == id.as_str()))
            .map(|(_, in_favour)| match in_favour {
                None => Answer::Open,
                Some(n) if *n < counted.ballots => Answer::No,
                // Unanimous so far: nobody at all, or an answer not seen yet, decides nothing.
                Some(_) if counted.ballots == 0 || counted.held_back > 0 => Answer::Open,
                Some(_) => Answer::Yes,
            })
            .fold(Answer::No, Answer::or)
    }
}

impl Counted {
    /// Closed, and nobody has passed: No, unless an answer not seen yet could still say otherwise.
    fn undecided(&self) -> Answer {
        if self.held_back > 0 {
            Answer::Open
        } else {
            Answer::No
        }
    }
}

pub(super) struct Leaf<T: Test> {
    pub test: PhantomData<T>,
    pub choice: Option<String>,
    pub about: BTreeMap<String, String>,
}

impl<T: Test> Condition for Leaf<T> {
    fn fulfilled<'a>(&'a self, _bus: &'a dyn Dispatch, _at: Utc) -> Answering<'a> {
        let answer = match Counted::read(&self.about) {
            Some(counted) if counted.closed => {
                // A tied choice has not won, whichever leaf asks.
                if counted.winners.is_empty()
                    || T::waits_for_the_tie(&counted, self.choice.as_deref())
                {
                    counted.undecided()
                } else {
                    T::answer(&counted, self.choice.as_deref())
                }
            }
            _ => Answer::Open,
        };
        Box::pin(ready(answer))
    }
}
