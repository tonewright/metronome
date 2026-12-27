# Working in Metronome

[README](README.md) says what Metronome does. [CONTRIBUTING](CONTRIBUTING.md) says what belongs here, the checks and the
commit format. The rest is how the code is written:

- **A rule sees a `Repo` and returns faults.** It reads no file and runs nothing itself. `Repo::open` alone asks Git and
  Cargo, and `over.rs` alone knows `over.txt`.
- **A fault says where it is and what is wrong**, in one line. The rule says how to mend it.
- **A built-in rule is made by `rule`**, as a user's is. What it needs, a user's rule can have.
- **No dependencies**, as every repository builds this for its checks. `json.rs` reads what `cargo metadata` prints. Read no
  manifest instead: they spell a dependency in more ways than a reader of ours would keep up with.
- **One implementation of each thing, few abstractions.** A rule gains a setting when a second repository needs it.
- **One test for each claim**, named as the claim, over files in memory. A test that must write
  some does so in `CARGO_TARGET_TMPDIR`, and asks Git without the `GIT_` variables a hook sets.
- **Comments document the public API**, in one or two lines. Private code has none, except to warn of a hazard.
- **Plain, short words in the present tense.**
- **Never run `cargo fmt`.** The code is formatted by hand.
