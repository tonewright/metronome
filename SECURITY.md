# Security

Metronome runs in tests, over files you already have. It runs `git ls-files` and `cargo metadata` in the repository it is
given, and writes nothing. A security issue is one where it runs or writes anything else, or reads outside that
repository, but for what a link in it leads to, or a file your test names in `words_in`.

Use **Security → Report a vulnerability** on GitHub to report problems privately.
If the button is unavailable, follow
[Tonewright’s reporting instructions](https://github.com/tonewright/.github/blob/main/SECURITY.md) to request a private contact.

Say what it did and how to see it. Fixes are made on the latest commit of `main`.
