// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{sources, Check, Repo, Rule};

fn told(rule: Rule, at: &str, text: &str) -> Vec<String> {
    rule.faults(&Repo::from([(at, text)])).iter().map(|fault| fault.to_string()).collect()
}

#[test]
fn a_file_is_measured_by_its_lines_of_code() {
    assert_eq!(told(sources::size(2), "a.rs", "// why\n\nlet a = 1;\n    // and\nlet b = 2;\n"), [""; 0]);
    assert_eq!(told(sources::size(2), "a.rs", "let a = 1;\nlet b = 2;\nlet c = 3; // why\n"), ["a.rs: 3 lines of code, over 2"]);
}

#[test]
fn a_source_names_the_licence_of_the_repository_and_no_other() {
    let read = |text: &str| told(sources::licence("MIT"), "a.rs", text);
    for text in ["// SPDX-FileCopyrightText: 2026 me\n// SPDX-License-Identifier: MIT\n", "/* SPDX-License-Identifier: MIT */"] {
        assert_eq!(read(text), [""; 0], "{text}");
    }
    for text in ["", "// SPDX-License-Identifier: MIT-0\n", "// MIT\n"] {
        assert_eq!(read(text), ["a.rs: does not name its licence, MIT"], "{text}");
    }
}

#[test]
fn a_file_or_a_folder_is_named_for_a_subject() {
    assert_eq!(told(sources::catch_all_names(), "src/util.rs", ""), ["src/util.rs: `util` names no subject"]);
    assert_eq!(told(sources::catch_all_names(), "misc/a.rs", ""), ["misc/a.rs: `misc` names no subject"]);
    assert_eq!(told(sources::catch_all_names(), "src/utility.rs", ""), [""; 0]);
}

#[test]
fn a_banned_word_is_found_but_where_the_checks_name_it() {
    let read = |at: &str| {
        let check = Check::new("", "tools/checks/").rule(sources::banned("rival", ["Rival", "Other"]));
        check.report(Repo::from([(at, "\n// as Rival does, a rival\n// rival\n")])).into_iter().next().into_iter().collect::<Vec<_>>()
    };
    assert_eq!(read("src/a.rs"), ["src/a.rs:2: [rival] contains `Rival`"]);
    assert_eq!(read("tools/checks-more/a.rs"), ["tools/checks-more/a.rs:2: [rival] contains `Rival`"]);
    assert_eq!(read("tools/checks/rules.rs"), [""; 0]);
}

#[test]
fn words_come_from_a_file_that_need_not_be_there() {
    let folder = env!("CARGO_TARGET_TMPDIR");
    std::fs::write(format!("{folder}/words.txt"), "One\n\n  Two \n").unwrap();
    assert_eq!(sources::words_in(format!("{folder}/words.txt")), ["One", "Two"]);
    assert_eq!(sources::words_in(format!("{folder}/gone.txt")), [""; 0]);
}

#[test]
fn a_key_is_found_and_not_shown() {
    let read = |digits: usize| told(sources::keys(), "a.toml", &format!("key = \"{}\"", "a".repeat(digits)));
    assert_eq!(read(64), ["a.toml:1: holds 64 hexadecimal digits"]);
    assert!([63, 65, 128].iter().all(|digits| read(*digits).is_empty()));
    let found = (0..=64).filter(|before| told(sources::keys(), "a.toml", &format!("{}{}\n", "-".repeat(*before), "a".repeat(64))).len() == 1);
    assert_eq!(found.count(), 65, "wherever it stands");
    let read = |at: &str| told(sources::keys(), at, &"a".repeat(64)).len();
    assert_eq!((read(".env"), read("run.sh"), read("Cargo.lock")), (1, 1, 0));
}

#[test]
fn a_path_from_a_machine_is_a_folder_on_a_drive_or_in_a_home() {
    for path in [r"C:\mods", r"C:\\mods\\a.txt", "D:/games/a", "/home/me", "/Users/me", "AppData"] {
        assert_eq!(told(sources::machine_paths(), "a.md", path), ["a.md:1: holds a path from someone's machine"], "{path}");
    }
    for path in [r"c:\mods", r"C:\a.dds", r#""C:\\""#, "C:/a.dds", "C:/a", "HTTP://example", "ABC:/mods", "home/me"] {
        assert_eq!(told(sources::machine_paths(), "a.md", path), [""; 0], "{path}");
    }
}
