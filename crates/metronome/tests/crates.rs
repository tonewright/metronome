// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{crates, Repo, Rule};

fn repo() -> Repo {
    Repo::default().with_package("crates/base/deep", "deep", &[]).with_package("crates/base/plain", "plain", &[])
}

fn told(rule: Rule, repo: Repo) -> Vec<String> {
    rule.faults(&repo).iter().map(|fault| fault.to_string()).collect()
}

#[test]
fn a_crate_uses_its_own_folder_and_earlier_ones() {
    let read = |deep: &[&str], words: &[&str]| {
        let repo = Repo::default().with_package("crates/base/deep", "deep", deep).with_package("crates/text/words", "words", words).with_package("crates/text/late", "late", &[]);
        told(crates::order(&["crates/base", "crates/text"]), repo)
    };
    assert_eq!(read(&[], &["deep", "late", "elsewhere"]), [""; 0]);
    assert_eq!(read(&["words", "late"], &[]), ["crates/base/deep/Cargo.toml: deep uses words", "crates/base/deep/Cargo.toml: deep uses late"]);
}

#[test]
fn a_crate_can_have_a_place_of_its_own_even_inside_a_folder_that_has_one() {
    let read = |folders| told(crates::order(folders), Repo::default().with_package("crates/one", "one", &["one-more"]).with_package("crates/one-more", "one-more", &[]).with_package("", "root", &["one"]));
    assert_eq!(read(&["crates/one-more", "crates/one", "."]), [""; 0]);
    assert_eq!(read(&["crates", "."]), [""; 0]);
    assert_eq!(read(&["crates", "crates/one-more", "."]), ["crates/one/Cargo.toml: one uses one-more"]);
    assert_eq!(read(&[".", "crates"]), ["Cargo.toml: root uses one"]);
}

#[test]
fn a_crate_without_a_place_in_the_order_is_a_fault_and_so_is_a_folder_without_a_crate() {
    assert_eq!(told(crates::order(&["crates/text"]), repo()), ["crates/base/deep/Cargo.toml: deep has no place in the order", "crates/base/plain/Cargo.toml: plain has no place in the order", "crates/text: holds no package"]);
    for rule in [crates::apart(&["crates/base", "crates/bas"]), crates::alone("crates/bas"), crates::named("", &["crates/base", "crates/bas"])] {
        assert_eq!(told(rule, repo()), ["crates/bas: holds no package"]);
    }
}

#[test]
fn folders_apart_use_their_own_crates_and_any_but_each_others() {
    let read = |east: &[&str]| {
        let repo = repo().with_package("crates/left/west", "west", &["deep"]).with_package("crates/right/east", "east", east).with_package("crates/right/dawn", "dawn", &[]);
        told(crates::apart(&["crates/left", "crates/right"]), repo)
    };
    assert_eq!(read(&["deep", "dawn"]), [""; 0]);
    assert_eq!(read(&["west"]), ["crates/right/east/Cargo.toml: east uses west"]);
}

#[test]
fn the_crates_of_a_folder_alone_use_none_of_each_other() {
    let read = |uses: &[&str]| told(crates::alone("crates/base"), repo().with_package("crates/base/odd", "odd", uses).with_package("crates/text/words", "words", &["deep"]));
    assert_eq!(read(&["words"]), [""; 0]);
    assert_eq!(read(&["deep"]), ["crates/base/odd/Cargo.toml: odd uses deep"]);
}

#[test]
fn a_crate_is_named_for_its_folder_after_the_prefix() {
    let read = |name: &str| told(crates::named("our-", &["crates/text"]), repo().with_package("crates/text/words", name, &[]));
    assert_eq!(read("our-words"), [""; 0]);
    assert_eq!(read("words"), ["crates/text/words/Cargo.toml: is named words, not our-words"]);
    assert_eq!(told(crates::named("our-", &["."]), Repo::default().with_package("", "any", &[])), [""; 0]);
}

#[test]
fn a_crate_is_measured_by_its_sources_without_its_tests_and_a_fixture_crate_is_not() {
    let read = |name: &str, more: &str| {
        let files = Repo::from([("crates/one/src/lib.rs", "// why\n\nlet a = 1;\nlet b = 2;\n"), (more, "let c = 3;\n")]);
        told(crates::size(2), files.with_package("crates/one", name, &[]))
    };
    assert_eq!(read("one", "crates/one/src/more.rs"), ["crates/one/Cargo.toml: 3 lines of code, over 2"]);
    for aside in ["crates/one/src/more/tests.rs", "crates/one/src/more_tests.rs", "crates/one/tests/more.rs", "crates/one-more/src/lib.rs"] {
        assert_eq!(read("one", aside), [""; 0], "{aside}");
    }
    assert_eq!(read("one-fixtures", "crates/one/src/more.rs"), [""; 0]);
}
