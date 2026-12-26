# Contributing to Metronome

## What belongs here

A rule that holds for every repository using Metronome, and that a machine can check. A rule for one repository is a
test in that repository, over the same `Repo`. Code that a product ships does not belong here: only tests link these
crates.

## Checks

```
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

[The workflow](.github/workflows/check.yml) runs them on Windows and Linux. The tests also check this repository against
its own rules.

Try a changed rule on every repository that uses Metronome before it lands. Add this to that repository's root manifest,
and remove it afterwards:

```toml
[patch."https://github.com/tonewright/metronome"]
metronome = { path = "<your checkout>/crates/metronome" }
spoiling = { path = "<your checkout>/crates/spoiling" }
```

Once the change lands, each repository takes it by raising its `rev`.

## Commits

One commit holds one whole change. The subject is a [Conventional Commit](https://www.conventionalcommits.org) of at
most 72 characters, `type(scope): what is now true`, without `!`. The body gives the cause, and what the rule found in
the repositories it was tried on. The last line is `Reviewed:`, with the reviews that took place; the maintainer who
merges it adds this. No attribution lines.

A contribution is under [GPL-3.0-or-later](LICENSE).
