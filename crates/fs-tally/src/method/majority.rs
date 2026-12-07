//! Majority: a choice wins only with strictly more than half of the ballots.
//!
//! Pattern: Strategy (shares its counting with supermajority through `share`).

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::read::{need_choices, singles};
use super::share::decide_by_share;
use crate::method::DecisionMethod;
use crate::rank::top_and_lead;
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `majority`.
pub(crate) struct Majority;

impl Keyed for Majority {
    fn key(&self) -> &'static str {
        "majority"
    }
}

impl DecisionMethod for Majority {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        singles("majority", choices, from_ref(ballot)).map(drop)
    }

    fn evaluate(
        &self,
        _arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let picks = singles("majority", choices, ballots)?;
        // votes * 2 > ballots  <=>  votes * 100 > 50 * ballots
        Ok(decide_by_share(
            choices,
            &picks,
            |v, n| v * 2 > n,
            "More than half of the ballots",
        ))
    }

    fn held_back_can_change(
        &self,
        _arguments: &Arguments,
        tally: &Tally,
        ballots: usize,
        held_back: usize,
    ) -> bool {
        if tally.winners.is_empty() {
            return held_back > 0;
        }
        let votes = top_and_lead(tally).0;
        votes * 2 <= (ballots + held_back) as u64
    }
}
