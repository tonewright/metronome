<h1 align="center">Metronome</h1>

<p align="center">A linter for the structure of your Rust repository.</p>

<p align="center">
  <a href="https://github.com/tonewright/metronome/actions/workflows/check.yml"><img src="https://github.com/tonewright/metronome/actions/workflows/check.yml/badge.svg?branch=main&amp;event=push" alt="Check Metronome"></a>
  <img src="https://img.shields.io/badge/Rust-1.88%2B-d9c08a?labelColor=161920" alt="Rust 1.88 or later">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0--or--later-d9c08a?labelColor=161920" alt="Licence: GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#install">Install</a> ·
  <a href="#rules">Rules</a> ·
  <a href="#write-your-own">Write your own</a> ·
  <a href="#known-faults">Known faults</a> ·
  <a href="#other-tools">Other tools</a>
</p>

Clippy checks your code. Metronome checks what is around it: which crate may use which, how long a file may grow, whether
every source names its licence, and whether the links in your docs lead anywhere.

```text
crates/base/colour/Cargo.toml: [crate-order] colour uses window
  [crate-order] a crate uses its own folder and earlier ones: move the shared code down, or the crate up
README.md:41: [doc-link] links docs/SETUP.md, which is not there
  [doc-link] link a file that Git tracks, by its path from the doc or from the root with a leading `/`
```

- **You pick the rules.** Take the ones you want, with your own limits, and [write others](#write-your-own) in a few lines
  of Rust.
- **Usable on an old repository.** [List what is already wrong](#known-faults), and the list can only shrink.
- **Exact about crates.** Cargo itself says which crate of the workspace uses which, however the manifest writes it.
- **Out of your way.** It has no dependencies, and is one test in a workspace of its own, so it adds nothing to your crates
  or their lock file.

## Install

Metronome is a tool, not a part of your program, so give it a small workspace of its own.

1. Make the folder `tools/checks` with this `Cargo.toml`:

   ```toml
   [package]
   name = "checks"
   edition = "2021"
   publish = false

   # Keeps it out of your own workspace.
   [workspace]

   [dependencies]
   metronome = { git = "https://github.com/tonewright/metronome", tag = "v0.2.0" }
   ```

2. If the `members` of your root `Cargo.toml` take in that folder, as `"tools/*"` does, add
   `exclude = ["tools/checks"]` beside them.

3. Write your rules in `tools/checks/tests/rules.rs`:

   ```rust,no_run,test_harness
   use metronome::{crates, docs, sources, Check};

   const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

   #[test]
   fn the_repository_holds_its_rules() {
       Check::new(ROOT, "tools/checks")
           .rule(crates::order(&["crates/base", "crates/text", "crates/app"]))
           .rule(sources::licence("MIT"))
           .rule(sources::size(500))
           .rule(docs::links())
           .hold();
   }
   ```

4. Run it, here and in CI:

   ```sh
   cargo test --manifest-path tools/checks/Cargo.toml
   ```

To have a plain `cargo test` run it too, make the folder a member of your workspace instead: leave out `[workspace]` and
step 2, and give `tools` a place in the order.

It needs Rust 1.88 or later and `git`, and checks the files that Git does not ignore. `ROOT` is the folder of the
repository. The rules about crates need your workspace's `Cargo.toml` to be there. Before 1.0 a rule may change in any
minor version, and the [changelog](CHANGELOG.md) says how to move. Metronome is not on crates.io.

## Rules

| Crates | Id | What it holds |
| :--- | :--- | :--- |
| `crates::order(folders)` | `crate-order` | every crate lies in one of the folders, and uses only its own folder and earlier ones |
| `crates::apart(folders)` | `crates-apart` | no crate in one of the folders uses one in another of them |
| `crates::alone(folder)` | `crates-alone` | no crate in the folder uses another in it |
| `crates::named(prefix, folders)` | `crate-name` | a crate is called the prefix and its folder's name |
| `crates::size(lines)` | `crate-size` | a crate's `src` has at most this many lines of code, without files of tests such as `tests.rs`. A `-fixtures` crate has no limit |

| Sources | Id | What it holds |
| :--- | :--- | :--- |
| `sources::size(lines)` | `file-size` | a `.rs` file has at most this many lines of code, tests included |
| `sources::licence(id)` | `licence` | every `.rs` file has an `SPDX-License-Identifier` line with this licence |
| `sources::catch_all_names()` | `catch-all-name` | no `.rs` file, and no folder with Rust code in it, is called `util`, `utils`, `common`, `helpers` or `misc` |
| `sources::banned(id, words)` | yours | no `.rs`, `.toml`, `.json` or `.cs` file contains one of the words |
| `sources::keys()` | `key` | no text file but a `.lock` holds 64 hexadecimal digits in a row, the form of a 256-bit key |
| `sources::machine_paths()` | `machine-path` | nor a path from someone's machine: a folder on a drive or in a home |

| Docs | Id | What it holds |
| :--- | :--- | :--- |
| `docs::size(characters)` | `doc-size` | a doc has at most this many characters outside its code blocks |
| `docs::lines(lines)` | `doc-lines` | a doc has at most this many lines |
| `docs::links()` | `doc-link` | a link leads to a file or folder of the repository. Web links are not followed |

A line of code is one that is neither blank nor a `//` comment. A folder that a crate rule names must hold a crate, so a
misspelt one is found, and `"."` is a crate at the root. `tonewright::rules` is the set that [tonewright](https://github.com/tonewright)'s own repositories
share, with their limits and the forms of their docs.

## Write your own

A rule is an id, a line on how to mend a fault, and a function that finds the faults:

```rust
use metronome::{rule, Repo};

let no_todo = rule("no-todo", "do it, or open an issue", |repo| {
    let lines = repo.lines(&[".rs"]).filter(|line| line.text.contains("TODO"));
    lines.map(|line| line.fault("is left to do")).collect()
});

// Try it on files in memory.
let repo = Repo::from([("src/lib.rs", "fn a() {}\n// TODO: b\n")]);
assert_eq!(no_todo.faults(&repo)[0].to_string(), "src/lib.rs:2: is left to do");
```

Add it with `.rule(no_todo)`, like any other.

| What a rule can read | From |
| :--- | :--- |
| Lines, with their numbers | `repo.lines(&[".rs"])`. The folder of the checks is left out, as your rules spell the words they look for |
| Whole files | `repo.files(&[".md"])`, or `repo.text(path)` for one |
| Whether a file or folder is there | `repo.holds(path)` |
| Crates, and which of the workspace's others they use | `repo.packages()` |

To share a rule between repositories, put a function that returns a `Rule` in a crate of yours. Run
`cargo doc --open -p metronome` in `tools/checks` for the full API.

## Known faults

To start in a repository that breaks the rules, list what is wrong today in `tools/checks/over.txt`, by the rule's id, a
count and the path:

```text
# What was there before the rules. This list only shrinks.
file-size 652 src/draw.rs
licence 1 src/old.rs
no-todo 3 src/lib.rs
```

The count is how many faults the file has, or its size for a rule about sizes. The test fails if the count grows. It also
fails if the count falls, until you lower or remove the row, so what is mended stays mended.

## Other tools

| To check | Use |
| :--- | :--- |
| the code itself | [Clippy](https://doc.rust-lang.org/clippy/), or [Dylint](https://github.com/trailofbits/dylint) for lints of your own |
| the licences, advisories and versions of your dependencies | [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) |
| that web links still work | [lychee](https://github.com/lycheeverse/lychee) |

Metronome reads text, not syntax: a rule that must know a type or a call belongs in Dylint. It has no config file and no
automatic fixes.

## Project

[Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

Licensed under [GPL-3.0-or-later](LICENSE). It runs only in your checks, so your own code keeps its licence.
