//! Borda count: with n choices, rank i (from 0) earns n-1-i points; unranked earn 0.
//!
//! Pattern: Strategy.

use std::slice::from_ref;

use fs_kernel_registry::Keyed;

use super::places::places;
use super::read::{lists, need_choices};
use crate::method::DecisionMethod;
use crate::rank::{count, from_totals, no_ballots};
use crate::{Arguments, Ballot, Result, Tally};

/// Strategy for the word `borda`.
pub(crate) struct Borda;

impl Keyed for Borda {
    fn key(&self) -> &'static str {
        "borda"
    }
}

impl DecisionMethod for Borda {
    fn check(&self, _arguments: &Arguments, choices: &[String], ballot: &Ballot) -> Result<()> {
        lists("borda", choices, from_ref(ballot), true).map(drop)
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
        let rankings = lists("borda", choices, ballots, true)?;
        if rankings.is_empty() {
            return Ok(no_ballots(choices));
        }
        let n = count(choices.len());
        let mut points = vec![0_i64; choices.len()];
        for ranking in rankings {
            for (pos, i) in ranking.into_iter().enumerate() {
                points[i] += n - 1 - count(pos);
            }
        }
        Ok(from_totals(choices, &points, true, places))
    }
}
