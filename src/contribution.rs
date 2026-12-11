use chrono::{DateTime, FixedOffset};

/// One of your commits, reduced to when it was made.
///
/// Nothing else is kept on purpose: no message, no repo or file names. That
/// way none of it can end up in the mirror by accident.
#[derive(Debug)]
pub struct Contribution {
    /// Author time with the author's own UTC offset, so the commit stays on
    /// the day it was made.
    pub when: DateTime<FixedOffset>,
}
