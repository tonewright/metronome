// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! What [tonewright](https://github.com/tonewright)'s repositories share: their rules and limits, and the forms of their
//! docs. They follow those repositories, and are of use to another only if it writes its docs the same way.

use crate::{crates, docs, rule, sources, Fault, Repo, Rule};

const KINDS: [&str; 5] = ["built, ", "partly built, ", "design, ", "superseded, ", "record, "];
const STATUS: usize = 300;
const RECORDS: [&str; 3] = ["FINDINGS ", "BUGS ", "decision "];

/// The rules every one of those repositories keeps, under this licence. Each adds the order and the names of its crates.
pub fn rules(licence: &str) -> Vec<Rule<'_>> {
    vec![
        crates::size(5_000),
        sources::size(500),
        sources::licence(licence),
        sources::catch_all_names(),
        sources::keys(),
        sources::machine_paths(),
        docs::size(24_000),
        docs::lines(200),
        docs::links(),
        records(),
        statuses(),
        indexed(),
    ]
}

/// `record`: no source cites a `FINDINGS`, `BUGS` or decision number, or a doc in `docs/` that is not in the repository.
pub fn records() -> Rule<'static> {
    rule("record", "say what the record says, as a reader of the source cannot reach it", |repo| {
        let numbered = |line: &str| RECORDS.iter().any(|word| line.split(word).skip(1).any(|rest| rest.starts_with(|c: char| c.is_ascii_digit())));
        let gone = |line: &str| line.match_indices("docs/").any(|(at, _)| line[at..].split_once(".md").is_some_and(|(doc, _)| !doc.contains(' ') && !repo.holds(&format!("{doc}.md"))));
        repo.lines(&sources::SOURCES).filter(|line| numbered(line.text) || gone(line.text)).map(|line| line.fault(format!("cites a record: {}", line.text.trim()))).collect()
    })
}

fn in_docs(repo: &Repo) -> impl Iterator<Item = (&str, &str)> {
    repo.files(&[".md"]).filter(|(at, _)| at.starts_with("docs/"))
}

/// `doc-status`: after its title, a doc in `docs/` says `**Status:**`, then built, partly built, design, superseded or
/// record, a comma and the rest, in under 300 characters.
pub fn statuses() -> Rule<'static> {
    rule("doc-status", "open the doc with `**Status:** built, <date>. <What it covers.>`", |repo| {
        let opens = |text: &str| {
            let status = text.split("\n\n").nth(1).and_then(|opening| opening.strip_prefix("**Status:** "));
            status.is_some_and(|status| KINDS.iter().any(|kind| status.starts_with(kind)) && status.chars().count() < STATUS)
        };
        in_docs(repo).filter(|(_, text)| !opens(text)).map(|(at, _)| Fault::at(at, "does not open with its status")).collect()
    })
}

/// `doc-index`: `DECISIONS.md` links every doc in `docs/`.
pub fn indexed() -> Rule<'static> {
    rule("doc-index", "add a row for the doc to DECISIONS.md", |repo| {
        let index = repo.text("DECISIONS.md");
        in_docs(repo).filter(|(at, _)| !index.contains(&format!("]({at})"))).map(|(at, _)| Fault::at(at, "has no row in DECISIONS.md")).collect()
    })
}
