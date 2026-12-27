// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Rules for Markdown files.

use crate::{rule, Fault, Rule};

/// `doc-size`: a doc holds at most `most` characters outside its code blocks.
pub fn size(most: usize) -> Rule<'static> {
    longer("doc-size", "characters", most, |text| prose(text).map(|(_, line)| line.chars().count() + 1).sum())
}

/// `doc-lines`: a doc holds at most `most` lines.
pub fn lines(most: usize) -> Rule<'static> {
    longer("doc-lines", "lines", most, |text| text.lines().count())
}

fn longer(id: &'static str, unit: &'static str, most: usize, measure: fn(&str) -> usize) -> Rule<'static> {
    rule(id, "cut what the reader does not need, or give the second subject a doc", move |repo| {
        let measured = repo.files(&[".md"]).map(|(at, text)| (at, measure(text)));
        measured.filter(|(_, count)| *count > most).map(|(at, count)| Fault::at(at, format!("{count} {unit}, over {most}")).weighing(count)).collect()
    })
}

/// `doc-link`: a link in a doc leads to a file or a folder of the repository. Web links, and the heading a link names, are
/// not checked.
pub fn links() -> Rule<'static> {
    rule("doc-link", "link a file that Git tracks, by its path from the doc or from the root with a leading `/`", |repo| {
        let mut faults = Vec::new();
        for (at, text) in repo.files(&[".md"]) {
            for (n, line) in prose(text) {
                let gone = targets(line).into_iter().filter(|to| !landed(at, to).is_some_and(|to| repo.holds(&to)));
                faults.extend(gone.map(|to| Fault::at(at, format!("links {to}, which is not there")).on_line(n)));
            }
        }
        faults
    })
}

// The lines outside code blocks, by number.
fn prose(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let mut open: Option<(char, usize)> = None;
    text.lines().enumerate().filter_map(move |(n, line)| {
        match (open, fence(line)) {
            (None, None) => return Some((n + 1, line)),
            (None, Some((mark, length, _))) => open = Some((mark, length)),
            (Some((mark, length)), Some((same, longer, true))) if mark == same && longer >= length => open = None,
            _ => {}
        }
        None
    })
}

// The mark of a line that opens or closes a code block, how often it stands there, and whether it stands alone. A line with
// a backtick after the mark is code in a sentence.
fn fence(line: &str) -> Option<(char, usize, bool)> {
    let line = line.trim();
    let mark = line.chars().next().filter(|mark| "`~".contains(*mark))?;
    let rest = line.trim_start_matches(mark);
    let length = line.len() - rest.len();
    (length >= 3 && !(mark == '`' && rest.contains('`'))).then_some((mark, length, rest.is_empty()))
}

fn targets(line: &str) -> Vec<String> {
    // What stands between two backticks is code, and no link. One without a second on its line opens nothing.
    let parts: Vec<&str> = line.split('`').collect();
    let line: String = parts.iter().enumerate().filter(|(n, _)| n % 2 == 0 || n + 1 == parts.len()).map(|(_, part)| *part).collect();
    let inline = line.match_indices("](").filter_map(|(from, _)| line[from + 2..].split_once(')')).map(|(to, _)| to);
    let defined = line.strip_prefix('[').filter(|rest| !rest.starts_with('^')).and_then(|rest| rest.split_once("]: ")).map(|(_, to)| to);
    let paths = inline.chain(defined).filter_map(|to| to.split_whitespace().next()).map(|to| to.trim_matches(['<', '>']));
    paths.filter(|to| !to.starts_with('#') && !to.contains("://") && !to.starts_with("mailto:")).map(str::to_string).collect()
}

fn landed(at: &str, to: &str) -> Option<String> {
    let mut parts: Vec<&str> = if to.starts_with('/') { Vec::new() } else { at.split('/').collect() };
    parts.pop();
    for part in to.split('#').next()?.split('/') {
        match part {
            "" | "." => {}
            ".." => drop(parts.pop()?),
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}
