// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;
use std::path::Path;

/// A repository's files, by path from the root with `/` between folders. A file has its text if a rule reads its kind, and
/// an empty text otherwise.
#[derive(Debug, Clone, Default)]
pub struct Repo(BTreeMap<String, String>);

const READ: [&str; 9] = [".rs", ".toml", ".json", ".md", ".yml", ".cs", ".csproj", ".txt", "LICENSE"];
const SKIPPED: [&str; 4] = ["target", "local", ".git", "node_modules"];

impl Repo {
    /// Reads the files under `root`, except in folders named `target`, `local`, `.git` and `node_modules`.
    pub fn read(root: &Path) -> Repo {
        let mut out = Repo::default();
        out.walk(root, "");
        out
    }

    fn walk(&mut self, folder: &Path, at: &str) {
        let entries = std::fs::read_dir(folder).unwrap_or_else(|why| panic!("{}: {why}", folder.display()));
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let at = if at.is_empty() { name.clone() } else { format!("{at}/{name}") };
            match entry.path().is_dir() {
                true if SKIPPED.contains(&name.as_str()) => {}
                true => self.walk(&entry.path(), &at),
                false => {
                    let text = if READ.iter().any(|end| name.ends_with(end)) { std::fs::read(entry.path()).unwrap_or_default() } else { Vec::new() };
                    self.0.insert(at, String::from_utf8_lossy(&text).into_owned());
                }
            }
        }
    }

    /// The path and text of each file whose path ends in one of `ends`, sorted by path.
    pub fn files<'a>(&'a self, ends: &'a [&'a str]) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
        self.0.iter().filter(move |(at, _)| ends.iter().any(|end| at.ends_with(end))).map(|(at, text)| (at.as_str(), text.as_str()))
    }

    /// The text of the file at `at`, or an empty string if there is none.
    pub fn text(&self, at: &str) -> &str {
        self.0.get(at).map_or("", String::as_str)
    }

    /// Whether there is a file or a folder at `at`.
    pub fn holds(&self, at: &str) -> bool {
        at.is_empty() || self.0.contains_key(at) || self.0.keys().any(|file| file.strip_prefix(at).is_some_and(|rest| rest.starts_with('/')))
    }
}

impl<const N: usize> From<[(&str, &str); N]> for Repo {
    fn from(files: [(&str, &str); N]) -> Repo {
        Repo(files.into_iter().map(|(at, text)| (at.to_string(), text.to_string())).collect())
    }
}
