//! The argument `places` of the methods that count totals: how many choices are to pass, 1 if not given.
//!
//! Pattern: Value object – one checked number; the methods that offer places read it here.

use crate::{Arguments, Error, Result};

/// The name of the argument.
const PLACES: &str = "places";

/// The checked number of places; no other argument is known.
pub(crate) fn places(arguments: &Arguments) -> Result<usize> {
    arguments.only(&[PLACES])?;
    let given = arguments.get(PLACES).unwrap_or(1);
    usize::try_from(given)
        .ok()
        .filter(|&n| n > 0)
        .ok_or(Error::InvalidPlaces(given))
}
