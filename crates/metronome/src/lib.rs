// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! The rules our repositories share, held by one test in each: `HOUSE.hold()` reads the repository and panics with
//! every fault it finds. A repository says what is its own in a [`House`], and tests a rule only it has over the same
//! [`Repo`].

mod docs;
mod order;
mod repo;
mod sizes;
mod sources;

use std::path::Path;

pub use order::Order;
pub use repo::Repo;

/// A repository, and what the shared rules ask of it alone.
#[derive(Debug, Clone, Copy)]
pub struct House<'a> {
    /// Its root folder.
    pub root: &'a str,
    /// The folder of the crate that holds the rules, from the root: `over.txt` there lists what is over a ceiling, and
    /// no word is looked for in it, as it names them.
    pub checks: &'a str,
    /// The order its crates come in.
    pub order: Order<'a>,
    /// What a crate past the first layer is named by, before its folder's name; none where a name is free.
    pub prefix: Option<&'a str>,
    /// Words no source of it holds, as they are spelled here: another project's names, a game's.
    pub unsaid: &'a [&'a str],
}

type Rule = fn(&House, &Repo) -> Vec<String>;

const RULES: [(&str, Rule); 11] = [
    ("a crate uses only what its order lets it", order::uses),
    ("a crate is named for its folder", order::names),
    ("a file, a crate and a doc stay under their ceilings", sizes::over),
    ("a source names its licence", sources::licences),
    ("nothing is named for having no subject", sources::grab_bags),
    ("no source points at another repository's records", sources::records),
    ("no source holds a word this repository leaves unsaid", sources::unsaid),
    ("no file holds a key or a machine's path", sources::machines),
    ("a doc opens with its status", docs::statuses),
    ("a doc has a row in DECISIONS.md", docs::indexed),
    ("a doc's link lands in the repository", docs::links),
];

impl House<'_> {
    /// Reads the repository and panics with every fault in it, each under its rule.
    pub fn hold(&self) {
        let told = self.faults(&self.read());
        assert!(told.is_empty(), "\n{}\n", told.join("\n"));
    }

    /// The repository as its files stand now.
    pub fn read(&self) -> Repo {
        Repo::read(Path::new(self.root))
    }

    /// What breaks a rule in `repo`: each broken rule's name, then its faults.
    pub fn faults(&self, repo: &Repo) -> Vec<String> {
        let broken = RULES.iter().map(|(rule, faults)| (rule, faults(self, repo))).filter(|(_, faults)| !faults.is_empty());
        broken.flat_map(|(rule, faults)| std::iter::once(format!("{rule}:")).chain(faults.into_iter().map(|fault| format!("  {fault}")))).collect()
    }

    fn is_checks(&self, at: &str) -> bool {
        at.strip_prefix(self.checks).is_some_and(|rest| rest.starts_with('/'))
    }
}
