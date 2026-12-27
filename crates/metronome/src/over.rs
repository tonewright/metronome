// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeMap;

use crate::repo::joined;
use crate::{Fault, Repo, Rule};

type Listed<'a> = BTreeMap<(&'a str, &'a str), usize>;

fn listed<'a>(rules: &[Rule], list: &str, text: &'a str) -> (Listed<'a>, Vec<String>) {
    let (mut out, mut wrong) = (Listed::new(), Vec::new());
    for (n, row) in text.lines().enumerate().filter(|(_, row)| !row.is_empty() && !row.starts_with('#')) {
        let mut parts = row.splitn(3, ' ');
        let read = (|| Some((parts.next()?, parts.next()?.parse().ok()?, parts.next()?)))();
        let why = match read {
            None => "is not `rule count path`",
            Some((id, _, _)) if rules.iter().all(|rule| rule.id != id) => "names no rule of this check",
            Some((id, count, path)) if out.insert((id, path), count).is_some() => "is there twice",
            Some(_) => continue,
        };
        wrong.push(format!("{list}:{}: `{row}` {why}", n + 1));
    }
    (out, wrong)
}

pub(crate) fn report(rules: &[Rule], repo: &Repo, list: &str) -> Vec<String> {
    let (listed, mut out) = listed(rules, list, repo.text(list));
    let mut found: Vec<(&Rule, Vec<Fault>)> = Vec::new();
    let faults: Vec<Vec<Fault>> = std::thread::scope(|threads| {
        let asked: Vec<_> = rules.iter().map(|rule| threads.spawn(|| rule.faults(repo))).collect();
        asked.into_iter().map(joined).collect()
    });
    for (rule, faults) in rules.iter().zip(faults) {
        match found.iter_mut().find(|(one, _)| one.id == rule.id) {
            Some((_, all)) => all.extend(faults),
            None => found.push((rule, faults)),
        }
    }
    for (rule, faults) in &found {
        let id = rule.id;
        let mut weights: BTreeMap<&str, usize> = BTreeMap::new();
        faults.iter().for_each(|fault| *weights.entry(&fault.path).or_default() += fault.weight);
        let before = out.len();
        for fault in faults {
            let most = listed.get(&(id, fault.path.as_str()));
            if most.is_none_or(|most| weights[fault.path.as_str()] > *most) {
                let known = most.map(|most| format!(" ({list} allows {most})")).unwrap_or_default();
                out.push(format!("{}: [{id}] {}{known}", fault.place(), fault.says));
            }
        }
        if out.len() > before {
            out.push(format!("  [{id}] {}", rule.mend));
        }
        for ((_, path), most) in listed.iter().filter(|((one, _), _)| *one == id) {
            match weights.get(path).copied().unwrap_or(0) {
                0 => out.push(format!("{list}: remove `{id} {most} {path}`, which is mended")),
                now if now < *most => out.push(format!("{list}: lower `{id} {most} {path}` to {now}")),
                _ => {}
            }
        }
    }
    out
}
