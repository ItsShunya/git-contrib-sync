use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;

use crate::contribution::Contribution;

/// The contributions found that aren't in the mirror yet, oldest first.
///
/// Commits are matched by author time, which survives rebases and cherry-picks,
/// so a commit found twice is only written once. The catch is that two commits
/// made in the same second count as one.
pub fn new_contributions(found: &[Contribution], in_mirror: &[Contribution]) -> Vec<Contribution> {
    let mirror_times: HashSet<_> = in_mirror.iter().map(|c| c.when).collect();

    let mut new: Vec<Contribution> = found
        .iter()
        .filter(|c| !mirror_times.contains(&c.when))
        .copied()
        .collect();
    new.sort_by_key(|c| c.when);
    new.dedup_by_key(|c| c.when);
    new
}

/// Number of contributions on each day, sorted by day. The day is the one in
/// each commit's own timezone.
pub fn per_day(contributions: &[Contribution]) -> BTreeMap<NaiveDate, usize> {
    let mut days = BTreeMap::new();
    for contribution in contributions {
        *days.entry(contribution.when.date_naive()).or_default() += 1;
    }
    days
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_utils::FORMAT;
    use chrono::DateTime;

    fn at(when: &str) -> Contribution {
        let when = DateTime::parse_from_str(when, FORMAT).unwrap();
        Contribution { when }
    }

    #[test]
    fn keeps_only_new_commits_once_and_in_order() {
        let found = [
            at("2024-03-02 10:00 +0000"),
            at("2024-03-01 10:00 +0000"),
            at("2024-03-02 10:00 +0000"),
            at("2024-03-03 12:00 +0200"),
        ];
        // Same moment as the last one found, written with another offset.
        let in_mirror = [at("2024-03-03 10:00 +0000")];

        let new: Vec<String> = new_contributions(&found, &in_mirror)
            .iter()
            .map(|c| c.when.format(FORMAT).to_string())
            .collect();
        assert_eq!(new, ["2024-03-01 10:00 +0000", "2024-03-02 10:00 +0000"]);
    }

    #[test]
    fn counts_per_day_in_the_commit_timezone() {
        // In UTC the first one is on Feb 29 and the second one on Mar 2.
        let days = per_day(&[
            at("2024-03-01 00:30 +0200"),
            at("2024-03-01 23:00 -0500"),
            at("2024-03-02 09:00 +0000"),
        ]);

        let days: Vec<String> = days.iter().map(|(day, n)| format!("{day} {n}")).collect();
        assert_eq!(days, ["2024-03-01 2", "2024-03-02 1"]);
    }
}
