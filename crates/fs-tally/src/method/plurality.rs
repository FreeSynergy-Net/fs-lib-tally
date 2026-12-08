//! Plurality: one choice per ballot, most votes wins (argument `places`: the first so many), a tie lists all tied.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::places::places;
use super::read::{need_choices, singles};
use crate::method::DecisionMethod;
use crate::rank::{from_totals, lead_can_change, no_ballots};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `plurality`.
pub(crate) struct Plurality;

impl Keyed for Plurality {
    fn key(&self) -> &'static str {
        "plurality"
    }
}

impl DecisionMethod for Plurality {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        singles("plurality", choices, from_ref(ballot)).map(drop)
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
        let picks = singles("plurality", choices, ballots)?;
        if picks.is_empty() {
            return Ok(no_ballots(choices));
        }
        let mut votes = vec![0_i64; choices.len()];
        for p in picks {
            votes[p] += 1;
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
