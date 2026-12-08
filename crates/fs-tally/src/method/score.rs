//! Score: highest sum of scores wins; a choice missing from a ballot counts as 0.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::places::places;
use super::read::{need_choices, scores};
use crate::method::DecisionMethod;
use crate::rank::{from_totals, no_ballots};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `score`.
pub(crate) struct Score;

impl Keyed for Score {
    fn key(&self) -> &'static str {
        "score"
    }
}

impl DecisionMethod for Score {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        scores("score", choices, from_ref(ballot), self.range()).map(drop)
    }

    fn check_arguments(&self, arguments: &Arguments) -> Result<()> {
        places(arguments).map(drop)
    }

    fn evaluate(
        &self,
        arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let places = places(arguments)?;
        let all = scores("score", choices, ballots, self.range())?;
        if all.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut sums = vec![0_i64; choices.len()];
        for (i, s) in all.into_iter().flatten() {
            sums[i] += i64::from(s);
        }
        Ok(from_totals(choices, &sums, true, places))
    }
}
