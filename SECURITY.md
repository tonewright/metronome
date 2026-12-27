# Security

Metronome runs in tests, over files you already have. It runs `git ls-files` and `cargo metadata` in the repository it is
given, and writes nothing. A security issue is one where it runs or writes anything else, or reads outside that
repository, but for what a link in it leads to, or a file your test names in `words_in`.

Report it in private on GitHub: **Security**, then **Report a vulnerability**. Say what it did and how to see it. Fixes
are made on the latest commit of `main`.
