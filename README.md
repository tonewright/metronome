# Metronome

[![Check Metronome](https://github.com/tonewright/metronome/actions/workflows/check.yml/badge.svg?branch=main&event=push)](https://github.com/tonewright/metronome/actions/workflows/check.yml)
[![Licence: GPL-3.0-or-later](https://img.shields.io/badge/licence-GPL--3.0--or--later-blue)](LICENSE)

**Hold a Rust repository to its own rules with one test.**

Metronome checks the order of your crates, the size of your files, your licence headers and the links in your docs, and
the test lists every fault. It has two crates, both for tests and without dependencies:

| Crate | What it does |
| :--- | :--- |
| [`metronome`](crates/metronome) | Checks a repository against the rules below and lists every fault |
| [`spoiling`](crates/spoiling) | Runs a reader over damaged copies of a file, the same copies on every run |

The rules are those of [tonewright](https://github.com/tonewright)'s own repositories. Yours sets its crate order, its
name prefix and its banned words. The rest is fixed, so read [the rules](#the-rules) before you take it.

## Check a repository

Make a crate for the test, here `tools/checks`, with this in its `Cargo.toml`:

```toml
[dev-dependencies]
metronome = { git = "https://github.com/tonewright/metronome", rev = "<commit>" }
```

Then write one test in it. `root` is the repository's folder, and `checks` is this crate's folder from there:

```rust,no_run
use metronome::{House, Order};

#[test]
fn the_repository_holds_its_rules() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    House { root, checks: "tools/checks", order: Order::Layers(&["base", "text"]), prefix: None, unsaid: &[] }.hold();
}
```

### The rules

| Rule | Detail |
| :--- | :--- |
| A crate depends only on what its place allows | `Order::Layers`: crates lie in `crates/<layer>/<crate>` and use their own layer and earlier ones; a crate of the first layer uses none. `Order::Apart`: the same, but the layers in `apart` never use each other. `Order::Row`: crates lie in `crates/<crate>` and use earlier ones |
| A crate is named for its folder | outside the first layer, with `prefix` before the folder's name; `prefix: None` turns this rule off |
| Sizes stay under a ceiling | 500 lines of code a file; 5,000 a crate without its tests, and no limit for a `-fixtures` crate; 200 lines a doc, and 24,000 characters outside code blocks |
| Every `.rs` file names its licence | `SPDX-License-Identifier: GPL-3.0-or-later` |
| No file or folder has a catch-all name | `util`, `utils`, `common`, `helpers`, `misc` |
| No source cites a record it cannot reach | a `FINDINGS` or `BUGS` number, a decision's number, a doc that is not in the repository |
| No source holds a banned word | the repository's own list, `unsaid` |
| No file holds a key or a path from someone's machine | 64 hexadecimal digits; a folder on a drive or in a home |
| A doc in `docs/` opens with its status and has a row in `DECISIONS.md` | `**Status:**`, one of built, partly built, design, superseded or record, then a date and what it covers, under 300 characters |
| A link in a doc leads to a file in the repository | web links are not followed |

A file that is already over a ceiling is listed in `over.txt`, in the `checks` folder, with its size: `652 src/draw.rs`,
or `243 docs/LOADER.md lines`. The test fails when the file grows, and when it shrinks until its row is lowered or
removed.

## Test a reader on damaged files

Add `spoiling` as a dev-dependency, with the same `git` and `rev` as `metronome`.

```rust
spoiling::each(b"a file the reader accepts", 16, 1_000, |bytes| {
    // Call the reader here. It may return an error; it must not panic or hang.
    let _ = std::str::from_utf8(bytes);
});
```

This makes 1,000 randomly damaged copies, then one copy for each 4-byte word of the first 16 bytes with that word set to
its largest value.

## Stability

Metronome follows what its author's repositories need, and a rule may change in any commit. Pin the commit you use. It
is installed from Git; there is no release on crates.io.

## Contributing

Bug reports and fixes are welcome. [CONTRIBUTING](CONTRIBUTING.md) says what belongs here and how a change is checked.

## Licence

[GPL-3.0-or-later](LICENSE)
