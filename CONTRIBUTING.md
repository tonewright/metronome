# Contributing to Metronome

## What belongs here

A rule about the structure of a repository that is of use to strangers, and that neither Clippy nor `cargo-deny` has. A
rule for one repository is written in that repository, with [`rule`](README.md#write-your-own). What only tonewright's
repositories need is in `tonewright.rs`. There is no config file and no command: the test is both.

## Reporting issues

For a missed violation or a false alarm, give the rule, the revision and the diagnostic you saw or
expected. Include the smallest invented file or directory tree that demonstrates the problem.

## Checks

```
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

[The workflow](.github/workflows/check.yml) runs them on Windows and Linux. The tests also check this repository against
its own rules.

Try a changed rule on every repository that uses Metronome before it lands. Add this to the manifest of its checks, and
remove it afterwards:

```toml
[patch."https://github.com/tonewright/metronome"]
metronome = { path = "<your checkout>/crates/metronome" }
```

Once the change lands, each repository takes it by raising its `tag`.

## Commits

One commit holds one whole change. The subject is a [Conventional Commit](https://www.conventionalcommits.org) of at
most 72 characters, `type(scope): what is now true`, without `!`. The body gives the cause, and what the rule found in
the repositories it was tried on. The last line is `Reviewed:`, with the reviews that took place; the maintainer who
merges it adds this. No attribution lines.

A contribution is under [GPL-3.0-or-later](LICENSE).
