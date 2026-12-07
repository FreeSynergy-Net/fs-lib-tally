//! Approval: each ballot approves any number of choices, most approvals wins.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::read::{lists, need_choices};
use crate::method::DecisionMethod;
use crate::rank::{from_totals, lead_can_change, no_ballots};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `approval`.
pub(crate) struct Approval;

impl Keyed for Approval {
    fn key(&self) -> &'static str {
        "approval"
    }
}

impl DecisionMethod for Approval {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        lists("approval", choices, from_ref(ballot), false).map(drop)
    }

    fn evaluate(
        &self,
        _arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let sets = lists("approval", choices, ballots, false)?;
        if sets.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut votes = vec![0_i64; choices.len()];
        for i in sets.into_iter().flatten() {
            votes[i] += 1;
        }
        Ok(from_totals(choices, &votes, true))
    }

    fn held_back_can_change(
        &self,
        _arguments: &Arguments,
        tally: &Tally,
        _ballots: usize,
        held_back: usize,
    ) -> bool {
        lead_can_change(tally, held_back)
    }
}
