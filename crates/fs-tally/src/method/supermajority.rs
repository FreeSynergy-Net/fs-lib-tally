//! Supermajority: a choice needs at least `threshold-percent` of the ballots (51..=100).
//!
//! Pattern: Strategy (shares its counting with majority through `share`).

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::read::{need_choices, singles};
use super::share::decide_by_share;
use crate::method::DecisionMethod;
use crate::rank::top_and_lead;
use crate::{Arguments, Ballot, Error, Result, Tally};

/// The name of the one argument.
const THRESHOLD: &str = "threshold-percent";

/// Strategy for the word `supermajority`. Argument: `threshold-percent`, 51..=100.
pub(crate) struct Supermajority;

/// The checked threshold in percent.
fn threshold(arguments: &Arguments) -> Result<u64> {
    arguments.only(&[THRESHOLD])?;
    let given = arguments
        .get(THRESHOLD)
        .ok_or_else(|| Error::MissingArgument(THRESHOLD.into()))?;
    match u64::try_from(given) {
        Ok(t @ 51..=100) => Ok(t),
        _ => Err(Error::InvalidThreshold(given)),
    }
}

impl Keyed for Supermajority {
    fn key(&self) -> &'static str {
        "supermajority"
    }
}

impl DecisionMethod for Supermajority {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        singles("supermajority", choices, from_ref(ballot)).map(drop)
    }

    fn check_arguments(&self, arguments: &Arguments) -> Result<()> {
        threshold(arguments).map(|_| ())
    }

    fn evaluate(
        &self,
        arguments: &Arguments,
        choices: &[String],
        ballots: &[Ballot],
    ) -> Result<Tally> {
        need_choices(choices)?;
        let t = threshold(arguments)?;
        let picks = singles("supermajority", choices, ballots)?;
        // Integer arithmetic, no rounding: votes * 100 >= threshold * ballots.
        let need = format!("At least {t}% of the ballots");
        Ok(decide_by_share(
            choices,
            &picks,
            |v, n| v * 100 >= t * n,
            &need,
        ))
    }

    fn held_back_can_change(
        &self,
        arguments: &Arguments,
        tally: &Tally,
        ballots: usize,
        held_back: usize,
    ) -> bool {
        if tally.winners.is_empty() {
            return held_back > 0;
        }
        // Without a valid threshold nothing is provable, so the answer is the careful one.
        let Ok(t) = threshold(arguments) else {
            return true;
        };
        let votes = top_and_lead(tally).0;
        votes * 100 < t * (ballots + held_back) as u64
    }
}
