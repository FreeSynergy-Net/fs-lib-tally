//! Consent: score 1 is an objection, 0 none. A choice without objections passes.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::read::{need_choices, scores};
use crate::method::DecisionMethod;
use crate::rank::{no_ballots, options, to_f64};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `consent`.
pub(crate) struct Consent;

impl Keyed for Consent {
    fn key(&self) -> &'static str {
        "consent"
    }
}

impl DecisionMethod for Consent {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        scores("consent", choices, from_ref(ballot), self.range()).map(drop)
    }

    fn range(&self) -> Option<(i32, i32)> {
        Some((0, 1))
    }

    fn evaluate(
        &self,
        _arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let all = scores("consent", choices, ballots, self.range())?;
        if all.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut objections = vec![0_i64; choices.len()];
        for (i, s) in all.into_iter().flatten() {
            objections[i] += i64::from(s);
        }
        let keys: Vec<i64> = objections.iter().map(|&o| -o).collect();
        let values: Vec<f64> = objections.iter().map(|&o| to_f64(o)).collect();
        let winners: Vec<String> = choices
            .iter()
            .zip(&objections)
            .filter(|&(_, &o)| o == 0)
            .map(|(c, _)| c.clone())
            .collect();
        let note = if winners.is_empty() {
            "Every choice has at least one objection, so nothing passes."
        } else {
            ""
        };
        Ok(Tally {
            winners,
            options: options(choices, &keys, &values),
            note: note.into(),
            // Every choice without an objection passes on its own: several places, not one.
            tied: false,
        })
    }
}
