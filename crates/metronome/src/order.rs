// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{House, Repo};

/// Which of a repository's crates may depend on which.
#[derive(Debug, Clone, Copy)]
pub enum Order<'a> {
    /// Crates lie in `crates/<layer>/<crate>`. A crate may depend on its own layer and earlier ones; a crate of the first
    /// layer, on none.
    Layers(&'a [&'a str]),
    /// As `Layers`, but the layers `apart`, which come after all of `layers`, never use each other: the engines of a
    /// repository that reads several, for example.
    Apart {
        /// The layers every later one may use, in order.
        layers: &'a [&'a str],
        /// The layers that use those and their own crates only.
        apart: &'a [&'a str],
    },
    /// Crates lie in `crates/<crate>`. A crate may depend on the ones before it.
    Row(&'a [&'a str]),
}

pub(crate) struct Crate<'a> {
    place: usize,
    name: String,
    pub(crate) folder: &'a str,
    uses: Vec<String>,
}

impl Order<'_> {
    fn place(&self, named: &str) -> Option<usize> {
        let (first, then): (&[&str], &[&str]) = match self {
            Order::Layers(layers) => (layers, &[]),
            Order::Apart { layers, apart } => (layers, apart),
            Order::Row(row) => (row, &[]),
        };
        first.iter().chain(then).position(|one| *one == named)
    }

    fn may(&self, one: usize, used: usize) -> bool {
        match self {
            Order::Layers(_) => used < one || used == one && one != 0,
            Order::Apart { layers, .. } => used < one && used < layers.len() || used == one && one != 0,
            Order::Row(_) => used < one,
        }
    }
}

pub(crate) fn crates<'a>(house: &House, repo: &'a Repo) -> (Vec<Crate<'a>>, Vec<String>) {
    let (mut out, mut astray) = (Vec::new(), Vec::new());
    let deep = if matches!(house.order, Order::Row(_)) { 2 } else { 3 };
    for (at, manifest) in repo.files(&["/Cargo.toml"]).filter(|(at, _)| at.starts_with("crates/")) {
        let folder = at.trim_end_matches("/Cargo.toml");
        let parts: Vec<&str> = folder.split('/').collect();
        match house.order.place(parts[1]) {
            Some(place) if parts.len() == deep => {
                let (name, uses) = named(manifest);
                out.push(Crate { place, name, folder, uses });
            }
            Some(_) if parts.len() > deep => {}
            _ => astray.push(format!("{folder} has no place in the order")),
        }
    }
    (out, astray)
}

fn named(manifest: &str) -> (String, Vec<String>) {
    let (mut section, mut package, mut uses) = ("", String::new(), Vec::new());
    for line in manifest.lines().map(str::trim).filter(|line| !line.starts_with('#')) {
        if line.starts_with('[') {
            section = line;
            if let Some((table, name)) = line.trim_end_matches(']').rsplit_once("dependencies.") {
                if !table.ends_with("dev-") {
                    uses.push(name.to_string());
                }
            }
        } else if let Some((key, value)) = line.split_once('=') {
            let key = key.trim().trim_end_matches(".workspace");
            match section {
                "[package]" if key == "name" => package = value.trim().trim_matches('"').to_string(),
                _ if section.ends_with("dependencies]") && !section.ends_with("dev-dependencies]") => uses.push(renamed(value).unwrap_or(key).to_string()),
                _ => {}
            }
        }
    }
    (package, uses)
}

fn renamed(value: &str) -> Option<&str> {
    value.split_once("package")?.1.split('"').nth(1)
}

pub(crate) fn uses(house: &House, repo: &Repo) -> Vec<String> {
    let (crates, mut faults) = crates(house, repo);
    for one in &crates {
        let barred = one.uses.iter().filter(|used| crates.iter().any(|other| other.name == **used && !house.order.may(one.place, other.place)));
        faults.extend(barred.map(|used| format!("{} uses {used}", one.name)));
    }
    faults
}

pub(crate) fn names(house: &House, repo: &Repo) -> Vec<String> {
    let Some(prefix) = house.prefix else { return Vec::new() };
    let crates = crates(house, repo).0;
    let faults = crates.iter().filter_map(|one| {
        let folder = one.folder.rsplit('/').next().unwrap_or_default();
        let due = if one.place == 0 { folder.to_string() } else { format!("{prefix}{folder}") };
        (one.name != due).then(|| format!("{} is named {}, not {due}", one.folder, one.name))
    });
    faults.collect()
}
