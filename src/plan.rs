use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};

use chrono::NaiveDate;

use crate::contribution::Contribution;

/// The contributions found that aren't in the mirror yet, oldest first.
///
/// Commits are matched by author time, which survives rebases and cherry-picks,
/// so a commit found twice is only written once, with the extensions of both.
/// The catch is that two commits made in the same second count as one.
pub fn new_contributions(found: &[Contribution], in_mirror: &[Contribution]) -> Vec<Contribution> {
    let mirror_times: HashSet<_> = in_mirror.iter().map(|c| c.when).collect();

    let mut new: Vec<Contribution> = found
        .iter()
        .filter(|c| !mirror_times.contains(&c.when))
        .cloned()
        .collect();
    new.sort_by_key(|c| c.when);
    // Keep the extensions of every copy. An old mirror under the same root
    // has copies with none.
    new.dedup_by(|next, kept| {
        let same = next.when == kept.when;
        if same {
            kept.extensions.append(&mut next.extensions);
        }
        same
    });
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

/// Number of contributions that changed each extension, most used first.
pub fn per_language(contributions: &[Contribution]) -> Vec<(&str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for contribution in contributions {
        for extension in &contribution.extensions {
            *counts.entry(extension).or_default() += 1;
        }
    }
    let mut counts: Vec<_> = counts.into_iter().collect();
    // The sort is stable, so ties stay in alphabetical order.
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;
    use crate::test_utils::{FORMAT, at};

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
    fn keeps_the_extensions_of_every_copy() {
        let mut original = at("2024-03-01 10:00 +0000");
        original.extensions.insert("rs".to_string());
        let found = [at("2024-03-01 10:00 +0000"), original];

        let new = new_contributions(&found, &[]);
        assert_eq!(new.len(), 1);
        assert!(new[0].extensions.contains("rs"));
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

    #[test]
    fn counts_per_language_most_used_first() {
        let mut rust = at("2024-03-01 10:00 +0000");
        rust.extensions.insert("rs".to_string());
        let mut both = at("2024-03-02 10:00 +0000");
        both.extensions = BTreeSet::from(["nix".to_string(), "rs".to_string()]);
        let none = at("2024-03-03 10:00 +0000");

        assert_eq!(per_language(&[rust, both, none]), [("rs", 2), ("nix", 1)]);
    }
}
