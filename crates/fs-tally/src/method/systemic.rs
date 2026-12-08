//! Systemic consensing: resistance 0..=10 per choice, least total resistance wins.
//!
//! Provisional: a choice missing from a ballot counts as the maximum, 10 (no statement is taken as
//! full resistance). The owner of a decision may change this once real use shows what people expect.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::places::places;
use super::read::{need_choices, scores};
use crate::method::DecisionMethod;
use crate::rank::{from_totals, no_ballots};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `systemic-consensing`.
pub(crate) struct SystemicConsensing;

impl Keyed for SystemicConsensing {
    fn key(&self) -> &'static str {
        "systemic-consensing"
    }
}

impl DecisionMethod for SystemicConsensing {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        scores(
            "systemic consensing",
            choices,
            from_ref(ballot),
            self.range(),
        )
        .map(drop)
    }

    fn range(&self) -> Option<(i32, i32)> {
        Some((0, 10))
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
        let all = scores("systemic consensing", choices, ballots, self.range())?;
        if all.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut sums = vec![10_i64 * i64::try_from(all.len()).unwrap_or(0); choices.len()];
        for (i, s) in all.into_iter().flatten() {
            sums[i] += i64::from(s) - 10;
        }
        Ok(from_totals(choices, &sums, false, places))
    }
}
