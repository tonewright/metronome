# Contributing to Metronome

**Status:** built, 2026-12-25. The checks a change passes and how its commit is written.

Read [the rules](CLAUDE.md) first: most of what one repository needs belongs in that repository.

## Checks

```
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo doc --locked --workspace --no-deps
```

[The workflow](.github/workflows/check.yml) runs them on Windows and Linux. Try a changed rule on every repository that
uses it, through a `[patch."https://github.com/tonewright/metronome"]` in that one's root manifest, taken out after.
Each then takes the new commit when it is next worked on.

## Commits

One commit holds one whole change. Its subject is a Conventional Commit of at most 72 characters, `type(scope): what is
now true`, never with `!`. The body says the cause and what the rule found. The last line is `Reviewed:` with the reviews
that took place. No attribution lines.

## Licence

A contribution is under [GPL-3.0-or-later](LICENSE).
