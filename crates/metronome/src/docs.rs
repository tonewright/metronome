// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{House, Repo};

const KINDS: [&str; 5] = ["built, ", "partly built, ", "design, ", "superseded, ", "record, "];
const STATUS: usize = 300;

pub(crate) fn statuses(_: &House, repo: &Repo) -> Vec<String> {
    let opens = |text: &str| {
        let status = text.split("\n\n").nth(1).and_then(|opening| opening.strip_prefix("**Status:** "));
        status.is_some_and(|status| KINDS.iter().any(|kind| status.starts_with(kind)) && status.chars().count() < STATUS)
    };
    let docs = repo.files(&[".md"]).filter(|(at, _)| !at.starts_with(".github/") && *at != "AGENTS.md");
    docs.filter(|(_, text)| !opens(text)).map(|(at, _)| at.to_string()).collect()
}

pub(crate) fn indexed(_: &House, repo: &Repo) -> Vec<String> {
    let index = repo.text("DECISIONS.md");
    let docs = repo.files(&[".md"]).filter(|(at, _)| at.starts_with("docs/"));
    docs.filter(|(at, _)| !index.contains(&format!("]({at})"))).map(|(at, _)| at.to_string()).collect()
}

pub(crate) fn links(_: &House, repo: &Repo) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, text) in repo.files(&[".md"]) {
        let links = text.match_indices("](").filter_map(|(from, _)| text[from + 2..].split_once(')')).map(|(to, _)| to);
        let own = links.filter(|to| !to.starts_with("http") && !to.starts_with('#'));
        faults.extend(own.filter(|to| !landed(at, to).is_some_and(|to| repo.holds(&to))).map(|to| format!("{at} links {to}")));
    }
    faults
}

/// Where `to`, a link of the doc at `at`, lands from the root; none past it.
fn landed(at: &str, to: &str) -> Option<String> {
    let mut parts: Vec<&str> = at.split('/').collect();
    parts.pop();
    for part in to.split('#').next()?.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()?),
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
