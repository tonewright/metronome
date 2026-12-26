# Metronome

Two Rust crates for tests, with no dependencies.

| Crate | What it does |
| :--- | :--- |
| [`metronome`](crates/metronome) | Checks a repository against the rules below and lists every fault |
| [`spoiling`](crates/spoiling) | Runs a reader over damaged copies of a file, the same copies on every run |

The rules are those of our own repositories. Each repository sets its crate order, its name prefix and its banned words;
the rest is fixed.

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

| Rule | Detail |
| :--- | :--- |
| A crate depends only on what its place allows | `Order::Layers`: crates of its own layer and earlier ones; a crate of the first layer depends on none. `Order::Row`: earlier crates |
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

## Contribute

[CONTRIBUTING](CONTRIBUTING.md) says what belongs here and how a change is checked. Licensed under
[GPL-3.0-or-later](LICENSE).
