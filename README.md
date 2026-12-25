# Metronome

**Status:** built, 2026-12-25. The rules our repositories share, as a test, and files spoilt at random.

Two crates for tests, with no dependencies:

| Crate | What |
| :--- | :--- |
| [`metronome`](crates/metronome) | Reads a repository and names every fault: crates out of order, files too large, a missing licence line, a doc with no status, a dead link |
| [`spoiling`](crates/spoiling) | Runs a reader over spoilt copies of a file, the same ones every run |

A repository has one test that holds it:

```rust
use metronome::{House, Order};

#[test]
fn the_repository_holds_its_rules() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    House { root, checks: "tools/checks", order: Order::Layers(&["base", "text"]), prefix: None, unsaid: &[] }.hold();
}
```

What is over a ceiling today stands in `over.txt` beside that test, a count and a path a row, and that list only shrinks:
`652 crates/run/ini/src/draw.rs`, or `243 docs/LOADER.md lines` for a doc's lines.

## The rules

| Rule | In numbers |
| :--- | :--- |
| A crate uses only what its order lets it | layers, or a row |
| A crate is named for its folder | past the first layer, after the repository's prefix |
| A file, a crate, a doc | 500 lines of code, 5,000 without its tests, 24,000 characters outside code and 200 lines |
| Every source names its licence | GPL-3.0-or-later |
| Nothing is named for having no subject | `util`, `utils`, `common`, `helpers`, `misc` |
| No source points at another repository's records | nor at a doc that is not here, nor at a decision by its number |
| No source holds a word the repository leaves unsaid | each repository's own list |
| No file holds a key or a machine's path | 64 hexadecimal digits; a drive's folder or a home |
| A doc opens with its status, has a row in DECISIONS, and its links land | under 300 characters |

## Find your way

[CLAUDE.md](CLAUDE.md) says what belongs here, [CONTRIBUTING.md](CONTRIBUTING.md) how a change is checked and committed.
