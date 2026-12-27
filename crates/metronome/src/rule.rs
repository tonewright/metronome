// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fmt;

use crate::Repo;

/// One place where a repository breaks a rule. It prints as `path:line: what is wrong`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub(crate) path: String,
    line: Option<usize>,
    pub(crate) says: String,
    pub(crate) weight: usize,
}

impl Fault {
    /// A fault of the file at `path`, and what is wrong with it.
    pub fn at(path: impl Into<String>, says: impl Into<String>) -> Fault {
        Fault { path: path.into(), line: None, says: says.into(), weight: 1 }
    }

    /// The same fault at a line, counted from 1.
    pub fn on_line(self, line: usize) -> Fault {
        Fault { line: Some(line), ..self }
    }

    /// The same fault counted as `weight` in `over.txt`, where another counts as 1: the lines of a file that is too long,
    /// for example.
    pub fn weighing(self, weight: usize) -> Fault {
        Fault { weight, ..self }
    }

    pub(crate) fn place(&self) -> String {
        self.line.map_or_else(|| self.path.clone(), |line| format!("{}:{line}", self.path))
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        write!(to, "{}: {}", self.place(), self.says)
    }
}

type Find<'a> = Box<dyn Fn(&Repo) -> Vec<Fault> + Sync + 'a>;

/// A rule: its id, how to mend what breaks it, and what finds its faults. [`rule`] makes one.
pub struct Rule<'a> {
    pub(crate) id: &'a str,
    pub(crate) mend: &'a str,
    find: Find<'a>,
}

/// Makes a rule. `id` is one word, which the report and `over.txt` call it by; `mend` says in one line how to mend a fault;
/// `find` returns every fault of a repository. The rules of a check run at the same time, each on a thread.
pub fn rule<'a>(id: &'a str, mend: &'a str, find: impl Fn(&Repo) -> Vec<Fault> + Sync + 'a) -> Rule<'a> {
    assert!(!id.is_empty() && !id.contains(char::is_whitespace), "a rule's id is one word, not {id:?}");
    Rule { id, mend, find: Box::new(find) }
}

impl Rule<'_> {
    /// Every fault of `repo`, whether or not `over.txt` lists it.
    pub fn faults(&self, repo: &Repo) -> Vec<Fault> {
        (self.find)(repo)
    }
}

impl fmt::Debug for Rule<'_> {
    fn fmt(&self, to: &mut fmt::Formatter) -> fmt::Result {
        to.debug_struct("Rule").field("id", &self.id).field("mend", &self.mend).finish_non_exhaustive()
    }
}
