# Changelog

## 0.2.0

A rule is now a value that you pick, set or write yourself.

- **Your own rules.** `rule` makes one from an id, a line on how to mend it and a function. It is reported, and its known
  faults are listed, like those of a built-in rule.
- **Any licence, any limits.** Nothing is fixed: a check has the rules you add to it.
- **Dependencies come from Cargo.** A renamed dependency, one with a dotted key and one renamed in the workspace were not
  seen before.
- **`over.txt` lists the known faults of every rule**, not of sizes alone.
- **Files come from Git.** A file it ignores is not checked, in whichever folder it lies.
- `key` and `machine-path` read every text file but a `.lock`, and `machine-path` finds a drive written with `/`.
- A link in a code block is no longer checked. A link with a title no longer fails, and one defined apart is checked.
- `spoiling` is removed. Use a fuzzer, such as [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz), or keep the last
  commit that has it, `9c990b9`.

To move from `House`:

| Before | Now |
| :--- | :--- |
| `House { root, checks, .. }.hold()` | `Check::new(root, checks).rules(tonewright::rules("GPL-3.0-or-later")).hold()`, and the rules below |
| `Order::Layers(&["base", "text"])` | `crates::order(&["crates/base", "crates/text", "tools"])` and `crates::alone("crates/base")` |
| `Order::Apart { layers, apart }` | the same with every folder, and `crates::apart(&[..])` for those apart |
| `Order::Row(&["one", "two"])` | `crates::order(&["crates/one", "crates/two", "tools"])` |
| `prefix: Some("our-")` | `crates::named("our-", &["crates/text"])`, and `crates::named("", &["crates/base"])` for the first layer |
| `unsaid: &WORDS` | `sources::banned("unsaid", WORDS)` |
| `652 src/draw.rs` in `over.txt` | `file-size 652 src/draw.rs`, or `crate-size`, `doc-size` or `doc-lines` |

The order now has a place for every package of the workspace, so name `tools` last if it holds one. In `over.txt`, a crate
is listed by the path of its `Cargo.toml`.

## 0.1.0

The rules of tonewright's repositories in one test, and `spoiling`.
