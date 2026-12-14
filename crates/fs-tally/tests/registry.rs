//! The words of the registry, the arguments each method takes and the score ranges it fixes.
mod common;
use common::*;
use fs_lib_tally::{Arguments, Error, evaluate_with_held_back, methods};

#[test]
fn the_eleven_words() {
    assert_eq!(
        methods().keys().collect::<Vec<_>>(),
        [
            "approval",
            "availability",
            "borda",
            "consent",
            "instant-runoff",
            "majority",
            "plurality",
            "schulze",
            "score",
            "supermajority",
            "systemic-consensing",
        ]
    );
}

#[test]
fn only_availability_consent_and_systemic_consensing_fix_a_range() {
    for m in methods().iter() {
        let expected = match m.key() {
            "availability" => Some((0, 2)),
            "consent" => Some((0, 1)),
            "systemic-consensing" => Some((0, 10)),
            _ => None,
        };
        assert_eq!(m.range(), expected, "{}", m.key());
    }
}

#[test]
fn a_method_refuses_an_argument_it_does_not_know() {
    let extra = Arguments::new().with("threshold-percent", 60);
    for m in methods().iter().filter(|m| m.key() != "supermajority") {
        assert_eq!(
            m.check_arguments(&extra),
            Err(Error::UnknownArgument("threshold-percent".into())),
            "{}",
            m.key()
        );
        assert_eq!(m.check_arguments(&Arguments::new()), Ok(()));
        let c = ids(&["a"]);
        assert!(fs_lib_tally::evaluate(m, &extra, &c, &[]).is_err());
        assert!(evaluate_with_held_back(m, &extra, &c, &[], 1).is_err());
    }
}

#[test]
fn supermajority_needs_its_threshold_and_nothing_else() {
    let all = methods();
    let m = all.get("supermajority").unwrap();
    assert_eq!(
        m.check_arguments(&Arguments::new()),
        Err(Error::MissingArgument("threshold-percent".into()))
    );
    let two = Arguments::new()
        .with("threshold-percent", 60)
        .with("quorum", 1);
    assert_eq!(
        m.check_arguments(&two),
        Err(Error::UnknownArgument("quorum".into()))
    );
    // values that would fold into the allowed range if they were cut to a byte
    for bad in [-1_i64, 256 + 60] {
        assert_eq!(
            m.check_arguments(&Arguments::new().with("threshold-percent", bad)),
            Err(Error::InvalidThreshold(bad))
        );
    }
}
