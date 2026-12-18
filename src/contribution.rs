use std::collections::BTreeSet;

use chrono::{DateTime, FixedOffset};
use git2::Time;

/// One of your commits, reduced to when it was made and, with `languages` on,
/// the extensions of the code files it changed.
///
/// Nothing else is kept on purpose: no message, no repo or file names. That
/// way none of it can end up in the mirror by accident.
#[derive(Debug, Clone)]
pub struct Contribution {
    /// Author time with the author's own UTC offset, so the commit stays on
    /// the day it was made.
    pub when: DateTime<FixedOffset>,
    /// Like "rs" or "py".
    pub extensions: BTreeSet<String>,
}

impl Contribution {
    /// git keeps a time as seconds since 1970 plus the UTC offset in minutes.
    /// Only a broken commit has values chrono can't handle, and those give None.
    pub fn from_git_time(time: Time) -> Option<Contribution> {
        let offset = FixedOffset::east_opt(time.offset_minutes() * 60)?;
        let utc = DateTime::from_timestamp(time.seconds(), 0)?;
        let when = utc.with_timezone(&offset);
        Some(Contribution {
            when,
            extensions: BTreeSet::new(),
        })
    }

    /// The other way round, for writing the mirror.
    pub fn to_git_time(&self) -> Time {
        let offset_minutes = self.when.offset().local_minus_utc() / 60;
        Time::new(self.when.timestamp(), offset_minutes)
    }
}
