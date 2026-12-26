// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Checks a repository against shared rules, in one test: [`House::hold`] reads the repository and panics with every
//! fault it finds. The README lists the rules. [`House`] holds what differs between repositories, and [`Repo`] lets a
//! repository test rules of its own over the same files.

#![warn(missing_docs)]

mod docs;
mod order;
mod repo;
mod sizes;
mod sources;

use std::path::Path;

pub use order::Order;
pub use repo::Repo;

/// A repository, and the settings of the rules for it.
#[derive(Debug, Clone, Copy)]
pub struct House<'a> {
    /// Its root folder.
    pub root: &'a str,
    /// The folder of the crate that holds the test, from the root. Its `over.txt` lists what is over a ceiling. The rules
    /// that search for words skip this folder, because it names them.
    pub checks: &'a str,
    /// Which crates may depend on which.
    pub order: Order<'a>,
    /// What the name of a crate outside the first layer begins with, before its folder's name; `None` allows any name.
    pub prefix: Option<&'a str>,
    /// Words that no source may contain, matched with their case: the names of other projects, for example.
    pub unsaid: &'a [&'a str],
}

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;

type Rule = fn(&House, &Repo) -> Vec<String>;

const RULES: [(&str, Rule); 11] = [
    ("a crate depends only on what its place allows", order::uses),
    ("a crate is named for its folder", order::names),
    ("sizes stay under a ceiling", sizes::over),
    ("every source names its licence", sources::licences),
    ("no file or folder has a catch-all name", sources::grab_bags),
    ("no source cites a record it cannot reach", sources::records),
    ("no source holds a banned word", sources::unsaid),
    ("no file holds a key or a path from someone's machine", sources::machines),
    ("a doc in docs/ opens with its status", docs::statuses),
    ("a doc in docs/ has a row in DECISIONS.md", docs::indexed),
    ("a link in a doc leads to a file in the repository", docs::links),
];

impl House<'_> {
    /// Reads the repository and panics if it breaks a rule, listing every fault under its rule.
    pub fn hold(&self) {
        let told = self.faults(&self.read());
        assert!(told.is_empty(), "\n{}\n", told.join("\n"));
    }

    /// Reads the repository's files.
    pub fn read(&self) -> Repo {
        Repo::read(Path::new(self.root))
    }

    /// The name of each rule `repo` breaks, followed by its faults, each indented by two spaces.
    pub fn faults(&self, repo: &Repo) -> Vec<String> {
        let broken = RULES.iter().map(|(rule, faults)| (rule, faults(self, repo))).filter(|(_, faults)| !faults.is_empty());
        broken.flat_map(|(rule, faults)| std::iter::once(format!("{rule}:")).chain(faults.into_iter().map(|fault| format!("  {fault}")))).collect()
    }

    fn is_checks(&self, at: &str) -> bool {
        at.strip_prefix(self.checks).is_some_and(|rest| rest.starts_with('/'))
    }
}
