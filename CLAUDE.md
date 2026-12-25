# Working in Metronome

**Status:** built, 2026-12-25. The rules of this repository, for people and agents alike.

Metronome keeps our repositories in time: the rules they share, held by one test in each, and the test that spoils a
file. It is a developer's tool, and no product ships it.

## What belongs here

A rule belongs when it is true of every repository that uses this, and a machine can hold it. What one repository alone
asks is a test of its own, over the same `Repo`. **Code a product would ship never belongs**: it goes to the library
whose subject it is. A crate here is linked by tests alone.

## Rules

- **Every fault says where it is and what is wrong**, in one line, so nobody has to read the rule.
- **A rule is tried on every repository before it lands**, and what it finds there is fixed or the rule is wrong.
- **No dependencies.** Every repository builds this for its tests.
- **Spoiling is the same every run.** A change of its numbers says so in its commit.
- **One subject, one implementation**, and few abstractions: a setting is added to `House` at the second repository that
  needs it.
- **Comments are for the public API**: one or two lines. Private code and tests carry none, but for a hazard.
- **One test a claim**, named as the claim, over files in memory.
- **Words**: plain, short, present tense.
- **Never run `cargo fmt`.** The code is hand-formatted.

`cargo test -p metronome` holds this repository to its own rules.
