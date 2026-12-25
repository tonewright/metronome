// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{House, Order};

#[test]
fn metronome_holds_its_own_rules() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    House { root, checks: "crates/metronome", order: Order::Row(&["metronome", "spoiling"]), prefix: None, unsaid: &["overtone", "Overtone", "Clef", "Stave", "Tessitura", "Urtext"] }.hold();
}
