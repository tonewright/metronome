// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::{order, House, Repo};

const CRATE: usize = 5_000;
const FILE: usize = 500;
const DOC: usize = 24_000;
const DOC_LINES: usize = 200;

/// The lines of `rust` that hold code: neither blank nor a comment alone.
fn code_lines(rust: &str) -> usize {
    rust.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("//")).count()
}

fn doc_text(markdown: &str) -> usize {
    markdown.split("```").step_by(2).map(|text| text.chars().count()).sum()
}

fn tests(at: &str) -> bool {
    at.split('/').map(|part| part.trim_end_matches(".rs")).any(|part| ["tests", "fixture", "bench", "examples"].contains(&part) || part.ends_with("_tests"))
}

pub(crate) fn over(house: &House, repo: &Repo) -> Vec<String> {
    let mut measured: BTreeMap<String, (usize, usize)> = repo.files(&[".rs"]).map(|(at, text)| (at.to_string(), (code_lines(text), FILE))).collect();
    for one in order::crates(house, repo).0.iter().filter(|one| !one.folder.ends_with("-fixtures")) {
        let own = repo.files(&[".rs"]).filter(|(at, _)| at.strip_prefix(one.folder).is_some_and(|rest| rest.starts_with("/src/") && !tests(rest)));
        measured.insert(one.folder.to_string(), (own.map(|(_, text)| code_lines(text)).sum(), CRATE));
    }
    for (at, text) in repo.files(&[".md"]) {
        measured.insert(at.to_string(), (doc_text(text), DOC));
        measured.insert(format!("{at} lines"), (text.lines().count(), DOC_LINES));
    }
    let list = format!("{}/over.txt", house.checks);
    let mut faults = Vec::new();
    let mut listed = BTreeMap::new();
    for row in repo.text(&list).lines().filter(|row| !row.is_empty() && !row.starts_with('#')) {
        match row.split_once(' ').and_then(|(count, at)| Some((at, count.parse::<usize>().ok()?))) {
            Some((at, count)) => drop(listed.insert(at, count)),
            None => faults.push(format!("{list} has a row that is no count and path: {row}")),
        }
    }
    for (at, &(count, ceiling)) in &measured {
        let most = listed.get(at.as_str()).copied().unwrap_or(ceiling);
        if count > most {
            faults.push(format!("{at} holds {count}, over {most}"));
        }
    }
    for (at, most) in listed {
        let (count, ceiling) = measured.get(at).copied().unwrap_or_default();
        if count <= ceiling {
            faults.push(format!("{at} is listed at {most} and holds {count}: take its row out"));
        } else if count < most {
            faults.push(format!("{at} is listed at {most} and holds {count}: list it at that"));
        }
    }
    faults
}
