// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules for the packages of the workspace. A folder is written from the root, and holds the packages at any depth in it;
//! `"."` is a package at the root. A folder that holds no package is a fault, as its name is likely wrong.

use crate::sources::code_lines;
use crate::{rule, Fault, Package, Repo, Rule};

fn empty(repo: &Repo, folders: &[&str]) -> Vec<Fault> {
    let holds = |folder: &str| repo.packages().iter().any(|package| package.is_in(folder));
    folders.iter().filter(|folder| !holds(folder)).map(|folder| Fault::at(*folder, "holds no package")).collect()
}

// The narrowest of `folders` that holds the package.
fn place(folders: &[&str], package: &Package) -> Option<usize> {
    (0..folders.len()).filter(|&n| package.is_in(folders[n])).max_by_key(|&n| folders[n].len())
}

fn barred(repo: &Repo, folders: &[&str], may: impl Fn(&Package, usize, usize) -> bool) -> Vec<Fault> {
    let mut faults = empty(repo, folders);
    for package in repo.packages() {
        let Some(own) = place(folders, package) else { continue };
        let used = package.uses.iter().filter(|used| {
            let other = repo.packages().iter().find(|other| other.name == **used);
            other.and_then(|other| place(folders, other)).is_some_and(|other| !may(package, own, other))
        });
        faults.extend(used.map(|used| Fault::at(package.file("Cargo.toml"), format!("{} uses {used}", package.name))));
    }
    faults
}

/// `crate-order`: every package lies in one of `folders`, and uses only packages of its own folder and of earlier ones.
/// Name a crate's own folder to give it a place of its own.
pub fn order<'a>(folders: &'a [&'a str]) -> Rule<'a> {
    rule("crate-order", "a crate uses its own folder and earlier ones: move the shared code down, or the crate up", move |repo| {
        let astray = repo.packages().iter().filter(|package| place(folders, package).is_none());
        let mut faults: Vec<Fault> = astray.map(|package| Fault::at(package.file("Cargo.toml"), format!("{} has no place in the order", package.name))).collect();
        faults.extend(barred(repo, folders, |_, own, other| other <= own));
        faults
    })
}

/// `crates-apart`: no package in one of `folders` uses one in another of them.
pub fn apart<'a>(folders: &'a [&'a str]) -> Rule<'a> {
    rule("crates-apart", "these folders do not know each other: move the shared code to one both may use", move |repo| barred(repo, folders, |_, own, other| own == other))
}

/// `crates-alone`: no package in `folder` uses another in it.
pub fn alone(folder: &str) -> Rule<'_> {
    rule("crates-alone", "the crates of this folder stand alone: join the two, or move one to a later folder", move |repo| barred(repo, &[folder], |_, _, _| false))
}

/// `crate-name`: a package in one of `folders` is called `prefix` and the name of its own folder. One at the root may have
/// any name.
pub fn named<'a>(prefix: &'a str, folders: &'a [&'a str]) -> Rule<'a> {
    rule("crate-name", "rename the crate or its folder", move |repo| {
        let mut faults = empty(repo, folders);
        for package in repo.packages().iter().filter(|package| !package.folder.is_empty() && place(folders, package).is_some()) {
            let due = format!("{prefix}{}", package.folder.rsplit('/').next().unwrap_or_default());
            if package.name != due {
                faults.push(Fault::at(package.file("Cargo.toml"), format!("is named {}, not {due}", package.name)));
            }
        }
        faults
    })
}

fn is_test(at: &str) -> bool {
    at.split('/').map(|part| part.trim_end_matches(".rs")).any(|part| ["tests", "fixture", "bench", "examples"].contains(&part) || part.ends_with("_tests"))
}

/// `crate-size`: the `src` of a package holds at most `most` lines of code, without files of tests such as `tests.rs`. Tests
/// inside another file count. A package whose name ends in `-fixtures` has no limit.
pub fn size(most: usize) -> Rule<'static> {
    rule("crate-size", "find the crate's second subject, and give it a crate", move |repo| {
        let measured = repo.packages().iter().filter(|package| !package.name.ends_with("-fixtures")).map(|package| {
            let sources = package.file("src/");
            let own = repo.files(&[".rs"]).filter(|(at, _)| at.strip_prefix(&sources).is_some_and(|rest| !is_test(rest)));
            (package, own.map(|(_, text)| code_lines(text)).sum::<usize>())
        });
        measured.filter(|(_, lines)| *lines > most).map(|(package, lines)| Fault::at(package.file("Cargo.toml"), format!("{lines} lines of code, over {most}")).weighing(lines)).collect()
    })
}
