// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::Command;
use std::thread::ScopedJoinHandle;

use crate::json::Json;
use crate::Fault;

/// A repository's files and packages, as rules see them. Paths are from the root, with `/` between folders.
#[derive(Debug, Clone, Default)]
pub struct Repo {
    files: BTreeMap<String, String>,
    packages: Vec<Package>,
    checks: String,
}

/// A package of the workspace.
#[derive(Debug, Clone)]
pub struct Package {
    /// Its name.
    pub name: String,
    /// Its folder, empty for a package at the root.
    pub folder: String,
    /// The names of the packages it depends on by path, for its code or its build script but not for its tests alone.
    pub uses: Vec<String>,
}

/// A line of a file.
#[derive(Debug, Clone, Copy)]
pub struct Line<'a> {
    /// The path of its file.
    pub path: &'a str,
    /// Its number, counted from 1.
    pub number: usize,
    /// Its text.
    pub text: &'a str,
}

const READERS: usize = 8;

impl Line<'_> {
    /// A fault at this line.
    pub fn fault(&self, says: impl Into<String>) -> Fault {
        Fault::at(self.path, says).on_line(self.number)
    }
}

impl Package {
    /// The path of a file in its folder.
    pub fn file(&self, name: &str) -> String {
        join(&self.folder, name)
    }

    /// Whether it lies in `folder`, at any depth. `"."` holds a package at the root alone.
    pub fn is_in(&self, folder: &str) -> bool {
        if folder == "." { self.folder.is_empty() } else { within(&self.folder, folder) }
    }
}

pub(crate) fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() { name.to_string() } else { format!("{folder}/{name}") }
}

fn within(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Repo {
    /// Reads the repository at `root`: the files Git tracks or would track, but for a new one in a folder named `target`,
    /// and the packages `cargo metadata` lists, if there is a `Cargo.toml` at `root`. Panics if Git or Cargo fails.
    pub fn open(root: &str) -> Repo {
        std::thread::scope(|threads| {
            let packages = threads.spawn(|| packages_of(root));
            Repo { files: files_of(root), packages: joined(packages), checks: String::new() }
        })
    }

    /// The same repository with one more package, for a test of a rule.
    pub fn with_package(mut self, folder: &str, name: &str, uses: &[&str]) -> Repo {
        self.packages.push(Package { name: name.to_string(), folder: folder.to_string(), uses: uses.iter().map(|used| used.to_string()).collect() });
        self
    }

    pub(crate) fn with_checks(self, checks: &str) -> Repo {
        Repo { checks: checks.to_string(), ..self }
    }

    /// The path and text of each file whose path ends in one of `ends`, sorted by path. A binary file's text is empty.
    pub fn files<'a>(&'a self, ends: &'a [&'a str]) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.files.iter().filter(move |(at, _)| ends.iter().any(|end| at.ends_with(end))).map(|(at, text)| (at.as_str(), text.as_str()))
    }

    /// Each line of those files, but of none in the folder of the checks, which names what rules search for.
    pub fn lines<'a>(&'a self, ends: &'a [&'a str]) -> impl Iterator<Item = Line<'a>> + 'a {
        self.searched(ends).flat_map(|(path, text)| lines_of(path, text))
    }

    // The lines that are `broken`, which is asked of a whole text first: few texts have such a line.
    pub(crate) fn lines_that<'a>(&'a self, ends: &'a [&'a str], broken: impl Fn(&str) -> bool + Copy + 'a) -> impl Iterator<Item = Line<'a>> + 'a {
        self.searched(ends).filter(move |(_, text)| broken(text)).flat_map(|(path, text)| lines_of(path, text)).filter(move |line| broken(line.text))
    }

    fn searched<'a>(&'a self, ends: &'a [&'a str]) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.files(ends).filter(|(at, _)| self.checks.is_empty() || !within(at, &self.checks))
    }

    /// The text of the file at `at`, or an empty string if there is none.
    pub fn text(&self, at: &str) -> &str {
        self.files.get(at).map_or("", String::as_str)
    }

    /// Whether there is a file or a folder at `at`. What lies in a submodule is not known, and taken to be there.
    pub fn holds(&self, at: &str) -> bool {
        at.is_empty() || self.files.contains_key(at) || self.files.keys().any(|file| within(file, at) || file.ends_with('/') && at.starts_with(file))
    }

    /// The packages of the workspace.
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }
}

impl<const N: usize> From<[(&str, &str); N]> for Repo {
    /// A repository of these paths and texts, for a test of a rule.
    fn from(files: [(&str, &str); N]) -> Repo {
        Repo { files: files.into_iter().map(|(at, text)| (at.to_string(), text.to_string())).collect(), ..Repo::default() }
    }
}

fn lines_of<'a>(path: &'a str, text: &'a str) -> impl Iterator<Item = Line<'a>> {
    text.lines().enumerate().map(move |(n, text)| Line { path, number: n + 1, text })
}

fn files_of(root: &str) -> BTreeMap<String, String> {
    let listed = told(root, "git", &["ls-files", "-z", "--cached", "--others", "--exclude-standard", "--exclude=target/"]);
    let paths: Vec<&str> = listed.split('\0').filter(|at| !at.is_empty()).collect();
    std::thread::scope(|threads| {
        let share = paths.len().div_ceil(READERS).max(1);
        let readers: Vec<_> = paths.chunks(share).map(|paths| threads.spawn(|| paths.iter().filter_map(|at| read(root, at)).collect::<Vec<_>>())).collect();
        readers.into_iter().flat_map(joined).collect()
    })
}

fn packages_of(root: &str) -> Vec<Package> {
    if !Path::new(root).join("Cargo.toml").is_file() {
        return Vec::new();
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    packages(&told(root, &cargo, &["metadata", "--no-deps", "--format-version", "1"]))
}

pub(crate) fn joined<T>(thread: ScopedJoinHandle<T>) -> T {
    thread.join().unwrap_or_else(|why| std::panic::resume_unwind(why))
}

fn told(root: &str, program: &str, args: &[&str]) -> String {
    let asked = || format!("`{program} {}` in {root}", args.join(" "));
    let mut command = Command::new(program);
    // Git sets these for its hooks, and they would name another folder than `root`.
    for name in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_COMMON_DIR", "GIT_PREFIX"] {
        command.env_remove(name);
    }
    let out = command.args(args).current_dir(root).output().unwrap_or_else(|why| panic!("{}: {why}", asked()));
    assert!(out.status.success(), "{}: {}", asked(), String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

// `None` for a file Git tracks that is deleted. A submodule is a folder: its path ends in `/`, and it has no text.
fn read(root: &str, at: &str) -> Option<(String, String)> {
    let path = Path::new(root).join(at);
    if path.is_dir() {
        return Some((format!("{}/", at.trim_end_matches('/')), String::new()));
    }
    let bytes = std::fs::read(path).ok()?;
    let text = if bytes.contains(&0) { String::new() } else { String::from_utf8_lossy(&bytes).into_owned() };
    Some((at.to_string(), text))
}

fn packages(metadata: &str) -> Vec<Package> {
    let told = Json::read(metadata).expect("cargo metadata prints JSON");
    let path = |value: &Json| value.text().unwrap_or_default().replace('\\', "/");
    let root = path(told.at("workspace_root"));
    let read = |package: &Json| {
        let manifest = path(package.at("manifest_path"));
        let folder = manifest.trim_end_matches("Cargo.toml").trim_end_matches('/');
        let folder = folder.strip_prefix(&root).unwrap_or(folder).trim_start_matches('/').to_string();
        let used = package.at("dependencies").list().iter().filter(|used| used.at("kind").text() != Some("dev") && used.at("path").text().is_some());
        // Cargo lists a dependency once for each table that has it.
        let uses: BTreeSet<String> = used.map(|used| path(used.at("name"))).collect();
        Package { name: path(package.at("name")), folder, uses: uses.into_iter().collect() }
    };
    told.at("packages").list().iter().map(read).collect()
}
