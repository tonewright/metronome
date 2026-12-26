// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use spoiling::{each, Noise};

#[test]
fn every_run_damages_a_file_the_same_way_cuts_some_copies_short_spares_some_heads_and_seldom_leaves_one_whole() {
    let file: Vec<u8> = (0..64).map(|n| n * 3 + 2).collect();
    let spoilt = || {
        let mut out: Vec<Vec<u8>> = Vec::new();
        each(&file, 16, 1_000, |bytes| out.push(bytes.to_vec()));
        out
    };
    let copies = spoilt();
    assert_eq!(copies, spoilt());
    assert!(copies.iter().filter(|copy| **copy == file).count() < 10);
    assert!(copies.iter().any(|copy| copy.len() < file.len()) && copies.iter().any(|copy| copy[..16.min(copy.len())] == file[..16.min(copy.len())]));
}

#[test]
fn each_word_of_a_files_head_claims_the_largest_number_once() {
    let file = [7; 14];
    let mut claimed = Vec::new();
    each(&file, 100, 0, |bytes| claimed.push(bytes.iter().position(|byte| *byte == 0xff)));
    assert_eq!(claimed, [Some(0), Some(4), Some(8)]);
}

#[test]
fn an_empty_file_is_left_empty() {
    let mut bytes = Vec::new();
    Noise::from(0).spoil(&mut bytes, 0);
    assert!(bytes.is_empty());
}
