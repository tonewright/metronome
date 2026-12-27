// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules for source files. Those that search for words skip the folder of the checks, as [`Repo::lines`] does.

use std::path::Path;

use crate::{rule, Fault, Repo, Rule};

pub(crate) const SOURCES: [&str; 4] = [".rs", ".toml", ".json", ".cs"];
const CATCH_ALLS: [&str; 5] = ["util", "utils", "common", "helpers", "misc"];
const HOMES: [&str; 3] = ["/home/", "/Users/", "AppData"];

/// How many lines of `rust` are neither blank nor a `//` comment.
pub fn code_lines(rust: &str) -> usize {
    rust.lines().map(str::trim).filter(|line| !line.is_empty() && !line.starts_with("//")).count()
}

/// `file-size`: a `.rs` file holds at most `most` lines of code, as [`code_lines`] counts them.
pub fn size(most: usize) -> Rule<'static> {
    rule("file-size", "find the file's second subject, and give it a file", move |repo| {
        let measured = repo.files(&[".rs"]).map(|(at, text)| (at, code_lines(text)));
        measured.filter(|(_, lines)| *lines > most).map(|(at, lines)| Fault::at(at, format!("{lines} lines of code, over {most}")).weighing(lines)).collect()
    })
}

/// `licence`: every `.rs` file has the line `SPDX-License-Identifier:` with this licence.
pub fn licence(licence: &str) -> Rule<'_> {
    rule("licence", "begin the file with its licence, as the other sources do", move |repo| {
        let named = |text: &str| text.lines().filter_map(|line| line.split_once("SPDX-License-Identifier:")).any(|(_, named)| named.trim_end_matches("*/").trim() == licence);
        repo.files(&[".rs"]).filter(|(_, text)| !named(text)).map(|(at, _)| Fault::at(at, format!("does not name its licence, {licence}"))).collect()
    })
}

/// `catch-all-name`: no `.rs` file, and no folder of a `.rs` or `.toml` file, is called `util`, `utils`, `common`, `helpers`
/// or `misc`.
pub fn catch_all_names() -> Rule<'static> {
    rule("catch-all-name", "name it for its subject, or move what it holds to where each subject is", |repo| {
        let caught = |at: &str| at.split('/').map(|part| part.trim_end_matches(".rs")).find(|part| CATCH_ALLS.contains(part)).map(str::to_string);
        repo.files(&[".rs", ".toml"]).filter_map(|(at, _)| Some(Fault::at(at, format!("`{}` names no subject", caught(at)?)))).collect()
    })
}

/// A rule called `id`: no `.rs`, `.toml`, `.json` or `.cs` file contains one of `words`, matched with their case.
pub fn banned<'a>(id: &'a str, words: impl IntoIterator<Item = impl Into<String>>) -> Rule<'a> {
    let words: Vec<String> = words.into_iter().map(Into::into).collect();
    rule(id, "say it without the word", move |repo| {
        repo.lines(&SOURCES).filter_map(|line| words.iter().find(|word| line.text.contains(*word)).map(|word| line.fault(format!("contains `{word}`")))).collect()
    })
}

/// The words in a file outside the repository's own, one a line, for [`banned`]: a list that Git ignores, for example.
/// Empty if there is no such file.
pub fn words_in(file: impl AsRef<Path>) -> Vec<String> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines().map(str::trim).filter(|word| !word.is_empty()).map(str::to_string).collect()
}

/// `key`: no text file holds a run of exactly 64 hexadecimal digits, the form of a 256-bit key. The report does not show it.
/// A `.lock` file, which is full of digests, is not read.
pub fn keys() -> Rule<'static> {
    rule("key", "take the key out, and out of Git's history; list a digest that is no secret in over.txt", |repo| {
        let held = |line: &str| line.split(|c: char| !c.is_ascii_hexdigit()).any(|run| run.len() == 64);
        found(repo, held, "holds 64 hexadecimal digits")
    })
}

/// `machine-path`: no text file holds a path from someone's machine, which is a folder on a drive or in a home.
pub fn machine_paths() -> Rule<'static> {
    rule("machine-path", "write the path from the repository, or make one up directly under a drive", |repo| {
        found(repo, |line| folder_of_a_drive(line) || HOMES.iter().any(|home| line.contains(home)), "holds a path from someone's machine")
    })
}

fn found(repo: &Repo, broken: impl Fn(&str) -> bool, says: &str) -> Vec<Fault> {
    repo.lines(&[""]).filter(|line| !line.path.ends_with(".lock") && broken(line.text)).map(|line| line.fault(says)).collect()
}

// A file directly under a drive is allowed: tests of paths make such names up.
fn folder_of_a_drive(line: &str) -> bool {
    line.match_indices([':']).any(|(at, _)| {
        let mut before = line[..at].chars().rev();
        let drive = before.next().is_some_and(|c| c.is_ascii_uppercase()) && !before.next().is_some_and(char::is_alphanumeric);
        let after = &line[at + 1..];
        if !drive || !after.starts_with(['\\', '/']) || after.starts_with("//") {
            return false;
        }
        let name = after.trim_start_matches(['\\', '/']);
        let rest = name.trim_start_matches(|c: char| c.is_alphanumeric() || "_-".contains(c));
        let file = rest.strip_prefix('.').is_some_and(|end| end.starts_with(|c: char| c.is_alphanumeric()));
        // With `/`, only what lies in a folder: `C:/a` is a name a test makes up.
        rest.len() < name.len() && !file && (after.starts_with('\\') || rest.starts_with(['/', '\\']))
    })
}
