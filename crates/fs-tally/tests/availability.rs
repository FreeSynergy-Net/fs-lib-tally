//! The rule of the date poll grid: the three answers are counted apart, "If needed" is not weighted, and the suggested
//! window follows the decision of the project owner (most commitments, then fewer "If needed", then the earliest).
//!
//! Herkunft: fs-decisions@5cd8806:crates/fs-decisions-simple/tests/grid.rs (first five tests; the sixth tests the preview of the frontend and stays there)
//!
//! Pattern: none (plain test functions, no shared state).
//! Tests: example-based on the pure functions.

mod common;
use common::{evaluate, ids, method, order, rank, scores, value, winners};
use fs_lib_tally::{AnswerCount, Ballot, Error, best_window, count_answers};

const NO: i32 = 0;
const IF_NEEDED: i32 = 1;
const YES: i32 = 2;

fn t(yes: u32, if_needed: u32, no: u32) -> AnswerCount {
    AnswerCount { yes, if_needed, no }
}

#[test]
fn the_three_answers_are_counted_apart_and_commitments_are_yes_plus_if_needed() {
    let counted = count_answers([YES, IF_NEEDED, NO, YES, NO]).unwrap();
    assert_eq!(counted, t(2, 1, 2));
    assert_eq!(counted.commitments(), 3);
}

#[test]
fn the_window_with_the_most_commitments_is_suggested() {
    assert_eq!(best_window(&[t(1, 1, 2), t(3, 0, 1), t(2, 0, 2)]), Some(1));
}

#[test]
fn on_a_tie_the_window_with_fewer_if_needed_wins_there_is_no_half_weight() {
    // 2 Yes + 2 If needed = 4 and 3 Yes + 1 If needed = 4: the second has fewer "If needed".
    assert_eq!(best_window(&[t(2, 2, 0), t(3, 1, 0)]), Some(1));
    assert_eq!(best_window(&[t(3, 1, 0), t(2, 2, 0)]), Some(0));
}

#[test]
fn on_a_further_tie_the_earliest_window_wins() {
    assert_eq!(best_window(&[t(2, 1, 1), t(2, 1, 1)]), Some(0));
}

#[test]
fn without_any_commitment_nothing_is_suggested() {
    assert_eq!(best_window(&[t(0, 0, 4), t(0, 0, 4)]), None);
    assert_eq!(best_window(&[]), None);
}

#[test]
fn a_window_with_only_if_needed_counts_as_a_commitment_and_can_be_suggested() {
    let counted = count_answers([IF_NEEDED, IF_NEEDED, NO]).unwrap();
    assert_eq!(counted, t(0, 2, 1));
    assert_eq!(counted.commitments(), 2);
    // Nobody said Yes, but "If needed" is a commitment: the window is suggested, not dropped.
    assert_eq!(best_window(&[t(0, 0, 3), t(0, 2, 1)]), Some(1));
    assert_eq!(best_window(&[t(0, 2, 1)]), Some(0));
}

#[test]
fn a_number_that_is_no_answer_is_refused() {
    for bad in [-1, 3] {
        assert_eq!(
            count_answers([YES, bad]),
            Err(Error::InvalidBallot("a score is outside 0..=2".into()))
        );
    }
}

#[test]
fn the_procedure_suggests_the_window_of_the_rule() {
    // a: 2 Yes + 1 If needed; b: 3 Yes; c: nobody can; d: like b but later.
    let c = ids(&["a", "b", "c", "d"]);
    let ballots = [
        scores(&[("a", YES), ("b", YES), ("c", NO), ("d", YES)]),
        scores(&[("a", YES), ("b", YES), ("d", YES)]),
        scores(&[("a", IF_NEEDED), ("b", YES), ("d", YES)]),
    ];
    let t = evaluate(&method("availability"), &c, &ballots).unwrap();
    assert_eq!(winners(&t), ["b"]);
    assert_eq!(order(&t), ["b", "d", "a", "c"]);
    assert_eq!(
        [rank(&t, "b"), rank(&t, "d"), rank(&t, "a"), rank(&t, "c")],
        [1, 1, 3, 4]
    );
    assert!((value(&t, "a") - 3.0).abs() < f64::EPSILON);
    assert!(t.note.contains("A person decides"));
}

#[test]
fn more_commitments_beat_fewer_if_needed() {
    let c = ids(&["a", "b"]);
    let ballots = [
        scores(&[("a", YES), ("b", IF_NEEDED)]),
        scores(&[("b", IF_NEEDED)]),
    ];
    let t = evaluate(&method("availability"), &c, &ballots).unwrap();
    assert_eq!(winners(&t), ["b"]);
    assert_eq!(order(&t), ["b", "a"]);
}

#[test]
fn the_procedure_suggests_nothing_without_a_commitment() {
    let c = ids(&["a", "b"]);
    let t = evaluate(&method("availability"), &c, &[scores(&[("a", NO)])]).unwrap();
    assert!(t.winners.is_empty() && t.note.contains("Nobody committed"));
    let t = evaluate(&method("availability"), &c, &[Ballot::Scores(vec![])]).unwrap();
    assert!(t.winners.is_empty() && !t.note.is_empty());
}
