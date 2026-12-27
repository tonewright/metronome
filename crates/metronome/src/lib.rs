// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! A linter for the structure of a Rust repository, run as one test. A [`Check`] holds the rules a repository picks, from
//! [`crates`], [`sources`] and [`docs`] or of its own by [`rule`], and [`Check::hold`] panics with every fault they find.

#![warn(missing_docs)]

pub mod crates;
pub mod docs;
mod json;
mod over;
mod repo;
mod rule;
pub mod sources;
pub mod tonewright;

pub use repo::{Line, Package, Repo};
pub use rule::{rule, Fault, Rule};

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;

/// The rules of one repository.
#[derive(Debug)]
pub struct Check<'a> {
    root: &'a str,
    checks: &'a str,
    rules: Vec<Rule<'a>>,
}

impl<'a> Check<'a> {
    /// A check of the repository at `root`, without rules yet. `checks` is the folder that holds the test, from the root: its
    /// `over.txt` lists known faults, and [`Repo::lines`] skips it.
    pub fn new(root: &'a str, checks: &'a str) -> Check<'a> {
        Check { root, checks: checks.trim_end_matches('/'), rules: Vec::new() }
    }

    /// Adds a rule. Rules with the same id count as one.
    pub fn rule(mut self, rule: Rule<'a>) -> Check<'a> {
        self.rules.push(rule);
        self
    }

    /// Adds several rules.
    pub fn rules(mut self, rules: impl IntoIterator<Item = Rule<'a>>) -> Check<'a> {
        self.rules.extend(rules);
        self
    }

    /// Reads the repository and panics if it breaks a rule, with the whole [`report`](Check::report), or if it has no folder
    /// `checks`.
    #[track_caller]
    pub fn hold(&self) {
        let repo = Repo::open(self.root);
        assert!(repo.holds(self.checks), "{} has no folder {:?}, which should hold this test", self.root, self.checks);
        let told = self.report(repo);
        assert!(told.is_empty(), "\n{}\n", told.join("\n"));
    }

    /// A line for each fault in `repo` that `over.txt` does not list, a line for each broken rule on how to mend it, and a
    /// line for each row of `over.txt` that is no longer true. Empty if the repository holds its rules.
    pub fn report(&self, repo: Repo) -> Vec<String> {
        over::report(&self.rules, &repo.with_checks(self.checks), &repo::join(self.checks, "over.txt"))
    }
}
