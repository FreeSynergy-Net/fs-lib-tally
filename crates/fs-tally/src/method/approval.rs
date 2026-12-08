//! Approval: each ballot approves any number of choices, the most approved fill the places (argument
//! `places`, 1 if not given). More choices at the cut line than places is a tie, however many approve them.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::places::places;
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
        let sets = lists("approval", choices, ballots, false)?;
        if sets.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut votes = vec![0_i64; choices.len()];
        for i in sets.into_iter().flatten() {
            votes[i] += 1;
        }
        Ok(from_totals(choices, &votes, true, places))
    }

    fn held_back_can_change(
        &self,
        arguments: &Arguments,
        tally: &Tally,
        _ballots: usize,
        held_back: usize,
    ) -> bool {
        places(arguments).map_or(true, |n| lead_can_change(tally, n, held_back))
    }
}
