// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{House, Order, Repo};

const LAYERS: House = House { root: "", checks: "tools/checks", order: Order::Layers(&["base", "text"]), prefix: None, unsaid: &["Rival"] };
const ROW: House = House { order: Order::Row(&["one", "two"]), ..LAYERS };
const DOC: &str = "# Title\n\n**Status:** built, 2026-12-25. What it covers.\n";

fn faults<const N: usize>(house: &House, files: [(&str, &str); N]) -> Vec<String> {
    let rows = house.faults(&Repo::from(files));
    rows.into_iter().filter_map(|row| row.strip_prefix("  ").map(str::to_string)).collect()
}

fn source(at: &str, line: &str) -> Vec<String> {
    faults(&LAYERS, [(at, &format!("// SPDX-License-Identifier: GPL-3.0-or-later\n{line}\n"))])
}

fn package(name: &str, uses: &str) -> String {
    format!("[package]\nname = \"{name}\"\n[dev-dependencies]\nlate.workspace = true\n{uses}")
}

#[test]
fn a_crate_of_a_layer_uses_its_own_and_those_before_it_and_one_of_the_first_no_other() {
    let read = |base: &str, text: &str| {
        let (base, text, plain) = (package("deep", base), package("words", text), package("late", ""));
        faults(&LAYERS, [("crates/base/deep/Cargo.toml", &base), ("crates/base/plain/Cargo.toml", &package("plain", "")), ("crates/text/words/Cargo.toml", &text), ("crates/text/late/Cargo.toml", &plain)])
    };
    assert_eq!(read("", "[dependencies]\ndeep.workspace = true\nlate = \"1\"\n"), [""; 0]);
    assert_eq!(read("[dependencies]\nplain = \"1\"\n", ""), ["deep uses plain"]);
    assert_eq!(read("[target.'cfg(windows)'.dependencies]\nother = { package = \"words\" }\n[dependencies.late]\n", ""), ["deep uses words", "deep uses late"]);
}

#[test]
fn a_layer_apart_uses_its_own_crates_and_the_layers_before_and_no_other_apart() {
    let house = House { order: Order::Apart { layers: &["base", "text"], apart: &["left", "right"] }, ..LAYERS };
    let read = |text: &str, right: &str| {
        let manifests = [package("deep", ""), package("words", text), package("west", ""), package("east", right), package("dawn", "")];
        let places = ["crates/base/deep/Cargo.toml", "crates/text/words/Cargo.toml", "crates/left/west/Cargo.toml", "crates/right/east/Cargo.toml", "crates/right/dawn/Cargo.toml"];
        faults(&house, std::array::from_fn::<_, 5, _>(|n| (places[n], manifests[n].as_str())))
    };
    assert_eq!(read("[dependencies]\ndeep = \"1\"\n", "[dependencies]\ndeep = \"1\"\nwords = \"1\"\ndawn = \"1\"\n"), [""; 0]);
    assert_eq!(read("[dependencies]\nwest = \"1\"\n", "[dependencies]\nwest = \"1\"\n"), ["east uses west", "words uses west"]);
}

#[test]
fn a_crate_of_a_row_uses_only_those_before_it() {
    let read = |one: &str, two: &str| faults(&ROW, [("crates/one/Cargo.toml", &package("one", one)), ("crates/two/Cargo.toml", &package("two", two)), ("crates/two/fuzz/Cargo.toml", "")]);
    assert_eq!(read("", "[dependencies]\none = \"1\"\n"), [""; 0]);
    assert_eq!(read("[dependencies]\ntwo = \"1\"\n", ""), ["one uses two"]);
}

#[test]
fn a_crate_with_no_place_in_the_order_is_a_fault() {
    let manifest = package("odd", "");
    assert_eq!(faults(&LAYERS, [("crates/odd/odd/Cargo.toml", &manifest), ("crates/base/Cargo.toml", &manifest)]), ["crates/base has no place in the order", "crates/odd/odd has no place in the order"]);
    assert_eq!(faults(&ROW, [("crates/odd/Cargo.toml", &manifest)]), ["crates/odd has no place in the order"]);
}

#[test]
fn a_crate_is_named_for_its_folder_and_past_the_first_layer_for_its_repository_too() {
    let house = House { prefix: Some("our-"), ..LAYERS };
    let read = |base: &str, text: &str| faults(&house, [("crates/base/a/Cargo.toml", &package(base, "")), ("crates/text/b/Cargo.toml", &package(text, ""))]);
    assert_eq!(read("a", "our-b"), [""; 0]);
    assert_eq!(read("our-a", "b"), ["crates/base/a is named our-a, not a", "crates/text/b is named b, not our-b"]);
}

#[test]
fn a_file_over_its_ceiling_is_listed_at_what_it_holds_and_its_row_goes_once_it_is_under() {
    let read = |lines: usize, list: &str| {
        let text = format!("// SPDX-License-Identifier: GPL-3.0-or-later\n\n{}", "let a = 1;\n".repeat(lines));
        faults(&LAYERS, [("src/a.rs", &text), ("tools/checks/over.txt", list)])
    };
    assert_eq!((read(500, ""), read(501, "# why\n501 src/a.rs\n")), (vec![], vec![]));
    assert_eq!(read(501, ""), ["src/a.rs holds 501, over 500"]);
    assert_eq!(read(503, "502 src/a.rs"), ["src/a.rs holds 503, over 502"]);
    assert_eq!(read(501, "502 src/a.rs"), ["src/a.rs is listed at 502 and holds 501: list it at that"]);
    assert_eq!(read(500, "502 src/a.rs"), ["src/a.rs is listed at 502 and holds 500: take its row out"]);
    assert_eq!(read(1, "src/a.rs"), ["tools/checks/over.txt has a row that is no count and path: src/a.rs"]);
}

#[test]
fn a_crate_is_its_sources_lines_its_tests_aside() {
    let many = format!("// SPDX-License-Identifier: GPL-3.0-or-later\n{}", "let a = 1;\n".repeat(500));
    let files: Vec<String> = (0..10).map(|n| format!("crates/one/src/{n}.rs")).collect();
    let read = |last: &str| {
        let mut all = [("", ""); 12];
        all[..10].iter_mut().zip(&files).for_each(|(row, at)| *row = (at, &many));
        let manifest = package("one", "");
        (all[10], all[11]) = ((last, "// SPDX-License-Identifier: GPL-3.0-or-later\nlet a = 1;\n"), ("crates/one/Cargo.toml", manifest.as_str()));
        faults(&ROW, all)
    };
    assert_eq!(read("crates/one/src/more.rs"), ["crates/one holds 5001, over 5000"]);
    assert_eq!((read("crates/one/src/more/tests.rs"), read("crates/one/src/more_tests.rs"), read("crates/one/tests/more.rs")), (vec![], vec![], vec![]));
}

#[test]
fn a_doc_is_held_by_its_text_outside_code_and_by_its_lines() {
    let read = |more: &str| faults(&LAYERS, [("docs/A.md", &format!("{DOC}\n{more}")), ("DECISIONS.md", &format!("{DOC}[A](docs/A.md)"))]);
    assert_eq!(read(&format!("```\n{}\n```\n", "a".repeat(24_000))), [""; 0]);
    assert_eq!(read(&"a".repeat(24_000 - DOC.len())), ["docs/A.md holds 24001, over 24000"]);
    assert_eq!(read(&"\n".repeat(197)), ["docs/A.md lines holds 201, over 200"]);
}

#[test]
fn a_source_names_its_licence_and_nothing_is_named_for_having_no_subject() {
    assert_eq!(faults(&LAYERS, [("src/a.rs", "")]), ["src/a.rs"]);
    assert_eq!((source("src/util.rs", ""), source("misc/a.rs", "")), (vec![String::from("src/util.rs")], vec![String::from("misc/a.rs")]));
}

#[test]
fn a_source_points_at_no_record_or_doc_that_is_not_here_and_names_no_decision_by_number() {
    for line in ["// FINDINGS 12", "// see BUGS 3", "// docs/GONE.md says so", "// (decision 4)"] {
        assert_eq!(source("src/a.rs", line), [format!("src/a.rs:2 {line}")]);
    }
    assert_eq!(source("src/a.rs", "// BUGS and FINDINGS, a decision taken, docs/ and README.md"), [""; 0]);
}

#[test]
fn a_word_left_unsaid_is_found_but_where_the_rules_name_it() {
    assert_eq!(source("src/a.rs", "// as Rival does"), ["src/a.rs:2 // as Rival does"]);
    assert_eq!(source("tools/checks/tests/rules.rs", "// as Rival does"), [""; 0]);
}

#[test]
fn a_file_holds_no_key_and_no_machines_path() {
    for line in [format!("\"{}\"", "a1".repeat(32)), String::from(r"C:\mods"), String::from(r"C:\\mods\\a.txt"), String::from("/home/me")] {
        assert_eq!(source("src/a.rs", &line), [format!("src/a.rs:2 {line}")]);
    }
    assert_eq!(source("src/a.rs", &format!(r#"{} c:\mods {} C:\a.dds "C:\\""#, "a1".repeat(31), "a1".repeat(33))), [""; 0]);
}

#[test]
fn a_doc_of_the_docs_folder_opens_with_its_status_and_has_a_row_in_the_index_and_another_needs_neither() {
    let read = |doc: &str, index: &str| faults(&LAYERS, [("docs/A.md", doc), ("DECISIONS.md", index), ("README.md", "# Title\n")]);
    assert_eq!(read(DOC, "[A](docs/A.md)"), [""; 0]);
    assert_eq!(read(DOC, ""), ["docs/A.md"]);
    for doc in ["# Title\n", "# Title\n\n**Status:** done.\n", &format!("# Title\n\n**Status:** built, {}\n", "a".repeat(300))] {
        assert_eq!(read(doc, "[A](docs/A.md)"), ["docs/A.md"], "{doc}");
    }
}

#[test]
fn a_docs_link_lands_on_a_file_or_a_folder_of_the_repository() {
    let read = |link: &str| faults(&LAYERS, [("crates/a/README.md", &format!("{DOC}[it]({link})")), ("src/lib.rs", "// SPDX-License-Identifier: GPL-3.0-or-later")]);
    for link in ["https://example.com", "#here", "../../src/lib.rs#L1", "../../src", "README.md", "../.."] {
        assert_eq!(read(link), [""; 0], "{link}");
    }
    for link in ["../src/lib.rs", "../../../a/README.md", "GONE.md"] {
        assert_eq!(read(link), [format!("crates/a/README.md links {link}")]);
    }
}
