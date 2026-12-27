// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{docs, tonewright, Check, Repo, Rule};

const STATED: &str = "# Title\n\n**Status:** built, 2026-12-25. What it covers.\n";

fn told(rule: Rule, repo: &Repo) -> Vec<String> {
    rule.faults(repo).iter().map(|fault| fault.to_string()).collect()
}

#[test]
fn a_doc_is_measured_by_its_text_outside_code_blocks_and_by_all_its_lines() {
    let repo = Repo::from([("A.md", "four\n```\na long line of code\n```\nfour\n")]);
    assert_eq!((told(docs::size(10), &repo), told(docs::lines(5), &repo)), (vec![], vec![]));
    assert_eq!(told(docs::size(9), &repo), ["A.md: 10 characters, over 9"]);
    assert_eq!(told(docs::lines(4), &repo), ["A.md: 5 lines, over 4"]);
}

#[test]
fn a_link_leads_to_a_file_or_a_folder_of_the_repository() {
    let read = |text: &str| told(docs::links(), &Repo::from([("crates/a/README.md", text), ("src/lib.rs", "")]));
    for to in ["https://example.com", "mailto:me@example.com", "#here", "../../src/lib.rs#L1", "../../src", "/src/lib.rs", "README.md", "../..", "README.md \"a title\"", "<README.md>"] {
        assert_eq!(read(&format!("\n[it]({to})")), [""; 0], "{to}");
    }
    for to in ["../src/lib.rs", "../../../a/README.md", "GONE.md"] {
        assert_eq!(read(&format!("\n[it]({to})")), [format!("crates/a/README.md:2: links {to}, which is not there")]);
    }
}

#[test]
fn a_link_defined_apart_is_checked_and_code_is_not() {
    let read = |text: &str| told(docs::links(), &Repo::from([("A.md", text)]));
    assert_eq!(read("[it][b] and [`it`](GONE.md)\n\n[b]: LOST.md"), ["A.md:1: links GONE.md, which is not there", "A.md:3: links LOST.md, which is not there"]);
    assert_eq!(read("`a[0](b)`\n```rust\na[0](b)\n~~~\na[0](b)\n```\n[^1]: a note\n~~~\na[0](b)\n~~~"), [""; 0]);
}

#[test]
fn code_in_a_sentence_and_a_fence_inside_a_longer_one_hide_nothing_after_them() {
    for before in ["```cargo test```", "````\n```\n````", "``` rust\n``` rust\n```", "run `cargo\ntest` and"] {
        let told = told(docs::links(), &Repo::from([("A.md", format!("{before} \n[x](GONE.md)").as_str())]));
        assert_eq!(told.len(), 1, "{before}: {told:?}");
    }
    assert_eq!(told(docs::links(), &Repo::from([("A.md", "run `cargo\ntest` and [x](GONE.md)")])).len(), 1);
}

#[test]
fn a_doc_in_docs_opens_with_its_status_and_has_a_row_in_the_index() {
    let read = |doc: &str, index: &str| {
        let repo = Repo::from([("docs/A.md", doc), ("DECISIONS.md", index), ("README.md", "# Title\n")]);
        [told(tonewright::statuses(), &repo), told(tonewright::indexed(), &repo)].concat()
    };
    assert_eq!(read(STATED, "[A](docs/A.md)"), [""; 0]);
    assert_eq!(read(STATED, ""), ["docs/A.md: has no row in DECISIONS.md"]);
    for doc in ["# Title\n", "# Title\n\n**Status:** done.\n", &format!("# Title\n\n**Status:** built, {}\n", "a".repeat(300))] {
        assert_eq!(read(doc, "[A](docs/A.md)"), ["docs/A.md: does not open with its status"], "{doc}");
    }
}

#[test]
fn a_source_cites_no_record_a_reader_cannot_reach() {
    let read = |line: &str| told(tonewright::records(), &Repo::from([("src/a.rs", line), ("docs/HERE.md", "")]));
    for line in ["// FINDINGS 12", "// see BUGS 3", "// docs/GONE.md says so", "// (decision 4)"] {
        assert_eq!(read(line), [format!("src/a.rs:1: cites a record: {line}")]);
    }
    assert_eq!(read("// BUGS and FINDINGS, a decision taken, docs/ and docs/HERE.md"), [""; 0]);
}

#[test]
fn the_shared_rules_hold_at_their_limits_and_fail_past_them() {
    let read = |more: usize| {
        let code = |lines: usize| format!("// SPDX-License-Identifier: MIT\n{}", "let a = 1;\n".repeat(lines));
        let files: Vec<(String, String)> = (0..10).map(|n| (format!("src/{n}.rs"), code(500))).chain([
            ("src/more/tests.rs".into(), code(500 + more)),
            ("src/last.rs".into(), code(more)),
            ("A.md".into(), "\n".repeat(200 + more)),
            ("B.md".into(), "a".repeat(23_999 + more)),
        ]).collect();
        let files: [(&str, &str); 14] = std::array::from_fn(|n| (files[n].0.as_str(), files[n].1.as_str()));
        Check::new("", "checks").rules(tonewright::rules("MIT")).report(Repo::from(files).with_package("", "one", &[]))
    };
    assert_eq!(read(0), [""; 0]);
    let faults: Vec<String> = read(1).into_iter().filter(|row| !row.starts_with("  ")).collect();
    assert_eq!(faults, ["Cargo.toml: [crate-size] 5001 lines of code, over 5000", "src/more/tests.rs: [file-size] 501 lines of code, over 500", "B.md: [doc-size] 24001 characters, over 24000", "A.md: [doc-lines] 201 lines, over 200"]);
}

#[test]
fn the_shared_rules_are_all_there() {
    let key = "a".repeat(64);
    let repo = Repo::from([("misc/a.rs", "// FINDINGS 1\n// /home/me\n"), ("docs/A.md", "[x](GONE.md)"), ("k.txt", &key)]);
    let told = Check::new("", "checks").rules(tonewright::rules("MIT")).report(repo);
    let ids: Vec<&str> = told.iter().filter_map(|row| row.strip_prefix("  [")?.split(']').next()).collect();
    assert_eq!(ids, ["licence", "catch-all-name", "key", "machine-path", "doc-link", "record", "doc-status", "doc-index"]);
}
