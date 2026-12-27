// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};
use std::process::Command;

use metronome::{crates, Check, Repo};

// In a hook of a linked worktree, Git names that repository to every command: without this, `init` would change it.
fn git(root: &Path, args: &[&str]) {
    let mut command = Command::new("git");
    for (name, _) in std::env::vars().filter(|(name, _)| name.starts_with("GIT_")) {
        command.env_remove(name);
    }
    assert!(command.args(args).current_dir(root).status().unwrap().success());
}

fn workspace(name: &str, files: &[(&str, &str)]) -> String {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&root);
    for (at, text) in files {
        let at = root.join(at);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, text).unwrap();
    }
    git(&root, &["init", "-q"]);
    root.to_str().unwrap().to_string()
}

const ROOT: &str = "[workspace]\nresolver = \"2\"\nmembers = [\"base/*\", \"text/*\"]\n[workspace.dependencies]\nh = { package = \"high\", path = \"text/high\" }\n";

fn package(name: &str, more: &str) -> String {
    format!("[package]\nname = \"{name}\"\nedition = \"2021\"\n[lib]\npath = \"lib.rs\"\n{more}\n")
}

#[test]
fn a_dependency_is_found_however_its_manifest_spells_it_and_one_of_tests_alone_is_not() {
    let spelt = [
        ("inline", "[dependencies]\nhigh = { path = \"../../text/high\" }"),
        ("dotted", "[dependencies]\nhigh.path = \"../../text/high\""),
        ("table", "[dependencies.h]\npackage = \"high\"\npath = \"../../text/high\""),
        ("shared", "[dependencies]\nh.workspace = true"),
        ("target", "[target.'cfg(windows)'.dependencies]\nh.workspace = true"),
        ("build", "[dependencies]\nh.workspace = true\n[build-dependencies]\nh.workspace = true"),
        ("tests", "[dev-dependencies]\nh.workspace = true"),
    ];
    let mut files: Vec<(String, String)> = vec![("Cargo.toml".into(), ROOT.into()), ("text/high/Cargo.toml".into(), package("high", "")), ("text/high/lib.rs".into(), String::new())];
    files.extend(spelt.iter().flat_map(|(name, more)| [(format!("base/{name}/Cargo.toml"), package(name, more)), (format!("base/{name}/lib.rs"), String::new())]));
    let files: Vec<(&str, &str)> = files.iter().map(|(at, text)| (at.as_str(), text.as_str())).collect();
    let root = workspace("spelt", &files);
    let mut told = check_of(&root).report(Repo::open(&root));
    told.pop();
    assert_eq!(told, ["build", "dotted", "inline", "shared", "table", "target"].map(|name| format!("base/{name}/Cargo.toml: [crate-order] {name} uses high")));
    let said = std::panic::catch_unwind(|| check_of(&root).hold()).unwrap_err();
    assert!(said.downcast_ref::<String>().unwrap().contains("[crate-order] build uses high"));
}

fn check_of(root: &str) -> Check<'_> {
    Check::new(root, "base").rule(crates::order(&["base", "text"]))
}

#[test]
#[should_panic(expected = "has no folder \"tools/chekcs\"")]
fn a_misspelt_folder_of_the_checks_is_refused() {
    Check::new(&workspace("misspelt", &[("tools/checks/rules.rs", "")]), "tools/chekcs/").hold();
}

#[test]
fn a_repository_without_crates_at_its_root_has_its_files_checked() {
    let repo = Repo::open(&workspace("bare", &[("src-tauri/Cargo.toml", "[package]"), ("README.md", "")]));
    assert_eq!((repo.packages().len(), repo.files(&[".md"]).count()), (0, 1));
}

#[test]
fn a_repository_is_the_files_git_does_not_ignore_and_cargo_did_not_build_and_a_binary_one_has_no_text() {
    let root = workspace("files", &[("Cargo.toml", &package("one", "[workspace]")), ("lib.rs", "// é\n"), (".gitignore", "local/\n"), ("local/a.rs", "mine"), ("tools/checks/target/a.rs", "built"), ("b.rs", "a\0b")]);
    std::fs::write(format!("{root}/local/kept.rs"), "kept").unwrap();
    git(Path::new(&root), &["add", "-f", "local/kept.rs", "b.rs"]);
    let names = |repo: &Repo| repo.files(&[".rs"]).map(|(at, _)| at.to_string()).collect::<Vec<_>>();
    let repo = Repo::open(&root);
    assert_eq!(names(&repo), ["b.rs", "lib.rs", "local/kept.rs"]);
    assert_eq!((repo.text("b.rs"), repo.text("lib.rs")), ("", "// é\n"));
    assert_eq!((repo.packages()[0].name.as_str(), repo.packages()[0].folder.as_str(), repo.packages()[0].file("lib.rs").as_str()), ("one", "", "lib.rs"));
    std::fs::remove_file(format!("{root}/b.rs")).unwrap();
    assert_eq!(names(&Repo::open(&root)), ["lib.rs", "local/kept.rs"]);
}

#[test]
fn a_file_or_a_folder_is_held_by_its_whole_name() {
    let repo = Repo::from([("src/lib.rs", "")]);
    assert!(["", "src", "src/lib.rs"].iter().all(|at| repo.holds(at)));
    assert!(!["sr", "src/lib", "lib.rs"].iter().any(|at| repo.holds(at)));
}

#[test]
fn a_repository_inside_another_is_a_folder_whose_files_are_taken_to_be_there() {
    let root = workspace("outer", &[("README.md", "")]);
    git(Path::new(&workspace("outer/vendor/sub", &[("a.rs", "")])), &["add", "a.rs"]);
    let repo = Repo::open(&root);
    assert!(["vendor", "vendor/sub", "vendor/sub/README.md"].iter().all(|at| repo.holds(at)));
    assert!(!repo.holds("vendor/other"));
}

#[test]
fn the_variables_git_sets_for_a_hook_do_not_lead_to_another_repository() {
    let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("hooked");
    if std::env::var_os("GIT_DIR").is_some_and(|dir| dir == folder.join(".git")) {
        let repo = Repo::open(folder.join("inner").to_str().unwrap());
        assert_eq!(repo.files(&[".rs"]).collect::<Vec<_>>(), [("a.rs", "")]);
        return;
    }
    let root = workspace("hooked", &[(".gitignore", "local/\n"), ("inner/a.rs", ""), ("inner/local/b.rs", "")]);
    let name = "the_variables_git_sets_for_a_hook_do_not_lead_to_another_repository";
    let told = Command::new(std::env::current_exe().unwrap()).args(["--exact", name]).env("GIT_DIR", folder.join(".git")).current_dir(root).output().unwrap();
    assert!(told.status.success(), "{}", String::from_utf8_lossy(&told.stdout));
}
