//! Date poll: every choice is a time window, a score is an answer (0 = No, 1 = If needed, 2 = Yes).
//!
//! The rule is the one of [`best_window`]: the window with the most commitments (Yes plus If needed,
//! no weighting) is suggested, then the one with fewer "If needed", then the earliest. So there is at
//! most ONE winner, also when windows share rank 1. Value is the number of commitments. A window a
//! ballot leaves out is not answered and counts for nothing.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::read::{need_choices, scores};
use crate::availability::ANSWERS;
use crate::method::DecisionMethod;
use crate::rank::{count, no_ballots, options, to_f64, undecided};
use crate::{AnswerCount, Arguments, Ballot, Result, Tally, best_window, count_answers};

/// Said next to every suggestion, so that nobody has to guess how it came about.
const RULE: &str = "Suggested: the most commitments (Yes plus If needed), then fewer If needed, then the earliest. A person decides.";

/// Strategy for the word `availability`.
pub(crate) struct Availability;

impl Keyed for Availability {
    fn key(&self) -> &'static str {
        "availability"
    }
}

impl DecisionMethod for Availability {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        scores("availability", choices, from_ref(ballot), self.range()).map(drop)
    }

    fn range(&self) -> Option<(i32, i32)> {
        Some(ANSWERS)
    }

    fn evaluate(
        &self,
        _arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let all = scores("availability", choices, ballots, self.range())?;
        if all.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut answers = vec![Vec::new(); choices.len()];
        for (i, score) in all.iter().flatten() {
            answers[*i].push(*score);
        }
        let windows = answers
            .into_iter()
            .map(count_answers)
            .collect::<Result<Vec<AnswerCount>>>()?;
        // More commitments always outweigh fewer "If needed": there are at most `all.len()` of those.
        let step = count(all.len()) + 1;
        let keys: Vec<i64> = windows
            .iter()
            .map(|w| i64::from(w.commitments()) * step - i64::from(w.if_needed))
            .collect();
        let values: Vec<f64> = windows
            .iter()
            .map(|w| to_f64(i64::from(w.commitments())))
            .collect();
        let Some(best) = best_window(&windows) else {
            return Ok(undecided(
                choices,
                &keys,
                &values,
                "Nobody committed to any window, so nothing is suggested.",
            ));
        };
        Ok(Tally {
            winners: vec![choices[best].clone()],
            options: options(choices, &keys, &values),
            note: RULE.into(),
            tied: false,
        })
    }
}
