// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

use metronome::{crates, tonewright, Check};

#[test]
fn metronome_holds_its_own_rules() {
    Check::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."), "crates/metronome")
        .rules(tonewright::rules("GPL-3.0-or-later"))
        .rule(crates::named("", &["crates"]))
        .hold();
}
