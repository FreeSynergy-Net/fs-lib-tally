//! Shared rank and tally helpers: the one place where ranks, winners and notes are built.
//!
//! Pattern: Template method as free functions (methods supply keys, this builds the `Tally`).

use crate::{OptionResult, Tally, Tie};

/// Note used by every method when there are no ballots.
pub(crate) const NO_BALLOTS: &str = "No ballots were cast, so nothing is decided.";

/// Exact conversion for the small numbers used here (vote counts and score sums).
#[allow(clippy::cast_precision_loss)]
pub(crate) fn to_f64(v: i64) -> f64 {
    v as f64
}

/// Converts a count to `i64`, saturating (counts never get near the limit).
pub(crate) fn count(v: usize) -> i64 {
    i64::try_from(v).unwrap_or(i64::MAX)
}

/// Options sorted by `keys` (higher is better), then by position; equal keys share a rank.
pub(crate) fn options(choices: &[String], keys: &[i64], values: &[f64]) -> Vec<OptionResult> {
    let mut order: Vec<usize> = (0..choices.len()).collect();
    order.sort_by(|&a, &b| keys[b].cmp(&keys[a]).then(a.cmp(&b)));
    let mut out: Vec<OptionResult> = Vec::with_capacity(order.len());
    let mut rank = 1_u16;
    for (pos, &i) in order.iter().enumerate() {
        if pos > 0 && keys[order[pos - 1]] != keys[i] {
            rank = u16::try_from(pos + 1).unwrap_or(u16::MAX);
        }
        out.push(OptionResult {
            choice: choices[i].clone(),
            value: values[i],
            rank,
        });
    }
    out
}

/// A tally from one total per choice; the best totals fill `places` places, and every choice with
/// the total at the cut line is listed. `higher_is_better` false means the lowest total wins. Where
/// higher is better, a place after the best total needs a total above zero.
pub(crate) fn from_totals(
    choices: &[String],
    totals: &[i64],
    higher_is_better: bool,
    places: usize,
) -> Tally {
    let keys: Vec<i64> = totals
        .iter()
        .map(|&t| if higher_is_better { t } else { -t })
        .collect();
    let values: Vec<f64> = totals.iter().map(|&t| to_f64(t)).collect();
    if higher_is_better && totals.iter().all(|&t| t == 0) {
        return undecided(
            choices,
            &keys,
            &values,
            "No choice received any support, so nothing is decided.",
        );
    }
    let mut sorted = keys.clone();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    let best = sorted.first().copied();
    let cut = sorted
        .get(places.min(sorted.len()).saturating_sub(1))
        .copied();
    let won: Vec<usize> = (0..choices.len())
        .filter(|&i| Some(keys[i]) >= cut)
        .filter(|&i| Some(keys[i]) == best || !higher_is_better || totals[i] > 0)
        .collect();
    let name = |&i: &usize| choices[i].clone();
    let winners: Vec<String> = won.iter().map(name).collect();
    // Too many winners: those with the total at the cut share what the ones above leave over.
    let tie = (won.len() > places).then(|| {
        let at_cut: Vec<usize> = won
            .iter()
            .copied()
            .filter(|&i| Some(keys[i]) == cut)
            .collect();
        let above = won.len() - at_cut.len();
        Tie::new(at_cut.iter().map(name).collect(), places - above)
    });
    let note = if tie.is_some() {
        "More choices share the last place than there is room for; all of them are listed as winners."
    } else {
        ""
    };
    Tally {
        tie,
        winners,
        options: options(choices, &keys, &values),
        note: note.into(),
    }
}

/// A tally with no winner and the given note; `keys`/`values` are as for [`options`].
pub(crate) fn undecided(choices: &[String], keys: &[i64], values: &[f64], note: &str) -> Tally {
    Tally {
        winners: Vec::new(),
        options: options(choices, keys, values),
        note: note.into(),
        tie: None,
    }
}

/// The tally for "no ballots".
pub(crate) fn no_ballots(choices: &[String]) -> Tally {
    let zeros = vec![0_i64; choices.len()];
    undecided(choices, &zeros, &vec![0.0; choices.len()], NO_BALLOTS)
}

/// The vote count behind a `value` (values of counting methods are whole numbers).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(crate) fn as_votes(value: f64) -> u64 {
    value.max(0.0) as u64
}

/// Votes of the best choice.
pub(crate) fn top_votes(tally: &Tally) -> u64 {
    tally.options.first().map_or(0, |o| as_votes(o.value))
}

/// Shared bound for plurality and approval: each held ballot adds at most 1 to any choice, so the
/// winners change only if the lowest of them is at most `held_back` above the best of the others,
/// or a place is still free.
pub(crate) fn lead_can_change(tally: &Tally, places: usize, held_back: usize) -> bool {
    if tally.winners.is_empty() || tally.tie.is_some() {
        return held_back > 0;
    }
    let (won, lost): (Vec<_>, Vec<_>) = tally
        .options
        .iter()
        .partition(|o| tally.winners.contains(&o.choice));
    let Some(best_lost) = lost.iter().map(|o| as_votes(o.value)).max() else {
        return false;
    };
    let lowest_won = won.iter().map(|o| as_votes(o.value)).min().unwrap_or(0);
    let free = won.len() < places && held_back > 0;
    free || lowest_won.saturating_sub(best_lost) <= held_back as u64
}
