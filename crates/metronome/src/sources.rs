// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{House, Repo};

const SOURCES: [&str; 4] = [".rs", ".toml", ".json", ".cs"];
const GRAB_BAGS: [&str; 5] = ["util", "utils", "common", "helpers", "misc"];
const RECORDS: [&str; 2] = ["FINDINGS ", "BUGS "];
const HOMES: [&str; 3] = ["/home/", "/Users/", "AppData"];

fn lines(house: &House, repo: &Repo, ends: &[&str], broken: impl Fn(&str) -> bool) -> Vec<String> {
    let mut faults = Vec::new();
    for (at, text) in repo.files(ends).filter(|(at, _)| !house.is_checks(at)) {
        faults.extend(text.lines().enumerate().filter(|(_, line)| broken(line)).map(|(n, line)| format!("{at}:{} {}", n + 1, line.trim())));
    }
    faults
}

pub(crate) fn licences(_: &House, repo: &Repo) -> Vec<String> {
    let lacking = repo.files(&[".rs"]).filter(|(_, text)| !text.contains("SPDX-License-Identifier: GPL-3.0-or-later"));
    lacking.map(|(at, _)| at.to_string()).collect()
}

pub(crate) fn grab_bags(_: &House, repo: &Repo) -> Vec<String> {
    let named = repo.files(&[".rs", ".toml"]).filter(|(at, _)| at.split('/').any(|part| GRAB_BAGS.contains(&part.trim_end_matches(".rs"))));
    named.map(|(at, _)| at.to_string()).collect()
}

pub(crate) fn records(house: &House, repo: &Repo) -> Vec<String> {
    let elsewhere = |line: &str| line.match_indices("docs/").any(|(at, _)| line[at..].split_once(".md").is_some_and(|(doc, _)| !doc.contains(' ') && !repo.holds(&format!("{doc}.md"))));
    let numbered = |line: &str, word: &str| line.split(word).skip(1).any(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
    lines(house, repo, &SOURCES, |line| elsewhere(line) || numbered(line, "decision ") || RECORDS.iter().any(|word| numbered(line, word)))
}

pub(crate) fn unsaid(house: &House, repo: &Repo) -> Vec<String> {
    lines(house, repo, &SOURCES, |line| house.unsaid.iter().any(|word| line.contains(word)))
}

pub(crate) fn machines(house: &House, repo: &Repo) -> Vec<String> {
    let key = |line: &str| line.split(|c: char| !c.is_ascii_hexdigit()).any(|run| run.len() == 64);
    lines(house, repo, &[".rs", ".toml", ".cs", ".csproj", ".md", ".yml"], |line| key(line) || folder_of_a_drive(line) || HOMES.iter().any(|home| line.contains(home)))
}

/// Whether `line` names a drive's folder; a file straight under a drive is a made-up one, of a test of paths.
fn folder_of_a_drive(line: &str) -> bool {
    line.match_indices(":\\").any(|(at, _)| {
        let name = line[at + 1..].trim_start_matches('\\');
        let after = name.trim_start_matches(|c: char| c.is_alphanumeric() || "_-".contains(c));
        let file = after.strip_prefix('.').is_some_and(|end| end.starts_with(|c: char| c.is_alphanumeric()));
        line[..at].ends_with(|c: char| c.is_ascii_uppercase()) && after.len() < name.len() && !file
    })
}
