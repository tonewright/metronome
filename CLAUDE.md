# Working in Metronome

[README](README.md) says what the two crates do. [CONTRIBUTING](CONTRIBUTING.md) says what belongs here, the checks and
the commit format. The rest is how the code is written:

- **A fault is one line** that says where it is and what is wrong, so nobody has to look up the rule.
- **No dependencies.** Every repository builds this for its tests.
- **The copies `spoiling` makes are the same on every run.** A commit that changes them says so.
- **One implementation of each thing, few abstractions.** `House` gains a setting when a second repository needs it.
- **One test for each claim**, named as the claim, over files in memory.
- **Comments document the public API**, in one or two lines. Private code has none, except to warn of a hazard.
- **Plain, short words in the present tense.**
- **Never run `cargo fmt`.** The code is formatted by hand.
