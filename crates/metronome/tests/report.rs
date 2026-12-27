// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{rule, sources, Check, Fault, Repo, Rule};

const LONG: &str = "let a = 1;\nlet b = 2;\nunsafe {}\nunsafe {}\n";

fn no_unsafe() -> Rule<'static> {
    rule("no-unsafe", "write it in safe code", |repo| repo.lines(&[".rs"]).filter(|line| line.text.contains("unsafe")).map(|line| line.fault("is unsafe")).collect())
}

fn told(over: &str) -> Vec<String> {
    let check = Check::new("", "checks").rule(sources::size(2)).rules([no_unsafe()]);
    check.report(Repo::from([("a.rs", LONG), ("checks/over.txt", over)]))
}

#[test]
fn a_report_has_a_line_for_each_fault_and_one_for_each_broken_rule() {
    assert_eq!(told(""), [
        "a.rs: [file-size] 4 lines of code, over 2",
        "  [file-size] find the file's second subject, and give it a file",
        "a.rs:3: [no-unsafe] is unsafe",
        "a.rs:4: [no-unsafe] is unsafe",
        "  [no-unsafe] write it in safe code",
    ]);
}

#[test]
fn a_known_fault_of_any_rule_is_listed_by_its_count_which_may_only_fall() {
    assert_eq!(told("# why\n\nfile-size 4 a.rs\nno-unsafe 2 a.rs\n"), [""; 0]);
    assert_eq!(told("file-size 4 a.rs\nno-unsafe 1 a.rs"), ["a.rs:3: [no-unsafe] is unsafe (checks/over.txt allows 1)", "a.rs:4: [no-unsafe] is unsafe (checks/over.txt allows 1)", "  [no-unsafe] write it in safe code"]);
    assert_eq!(told("file-size 5 a.rs\nno-unsafe 2 a.rs\nno-unsafe 1 gone.rs"), ["checks/over.txt: lower `file-size 5 a.rs` to 4", "checks/over.txt: remove `no-unsafe 1 gone.rs`, which is mended"]);
}

#[test]
fn a_row_that_cannot_be_read_is_a_fault() {
    let rows = "file-size 4 a.rs\nno-unsafe 2 a.rs\n4 a.rs\nno-such 1 a.rs\nno-unsafe 2 a.rs";
    assert_eq!(told(rows), ["checks/over.txt:3: `4 a.rs` is not `rule count path`", "checks/over.txt:4: `no-such 1 a.rs` names no rule of this check", "checks/over.txt:5: `no-unsafe 2 a.rs` is there twice"]);
}

#[test]
fn rules_with_one_id_count_as_one() {
    let check = Check::new("", "").rule(sources::banned("word", ["one"])).rule(sources::banned("word", ["two"]));
    let read = |over: &str| check.report(Repo::from([("a.rs", "one\ntwo\n"), ("over.txt", over)]));
    assert_eq!(read("word 2 a.rs"), [""; 0]);
    assert_eq!(read(""), ["a.rs:1: [word] contains `one`", "a.rs:2: [word] contains `two`", "  [word] say it without the word"]);
}

#[test]
#[should_panic(expected = "a rule's id is one word")]
fn an_id_that_over_txt_could_not_name_is_refused() {
    rule("two words", "", |_| vec![Fault::at("a.rs", "")]);
}
