// SPDX-FileCopyrightText: 2026 stringwright
// SPDX-License-Identifier: GPL-3.0-or-later

//! Damaged copies of a file, the same ones on every run, for testing a reader of untrusted bytes: over [`each`] it may
//! return an error, but must not panic or hang.

#![warn(missing_docs)]

// SplitMix64's.
const STEP: u64 = 0x9e37_79b9_7f4a_7c15;

/// A generator of random-looking numbers, the same for the same start.
#[derive(Debug, Clone)]
pub struct Noise(u64);

impl Noise {
    /// The generator that begins at `start`.
    pub fn from(start: u64) -> Noise {
        Noise(start ^ STEP)
    }

    /// The next number, less than `most`. Panics if `most` is 0.
    pub fn below(&mut self, most: usize) -> usize {
        self.0 = self.0.wrapping_add(STEP);
        let mut mixed = self.0;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((mixed ^ (mixed >> 31)) % most as u64) as usize
    }

    /// Overwrites one to six short runs of `bytes` with values that readers often mishandle, such as 0 and 0xff. Half the
    /// time all of them fall in the first `head` bytes, where a file states its sizes. One time in six, also cuts it short.
    pub fn spoil(&mut self, bytes: &mut Vec<u8>, head: usize) {
        if bytes.is_empty() {
            return;
        }
        let within = if self.below(2) == 0 { bytes.len().min(head.max(1)) } else { bytes.len() };
        for _ in 0..=self.below(6) {
            let at = self.below(within);
            let value = [0, 1, 0x7f, 0x80, 0xff, self.below(256) as u8][self.below(6)];
            let run = [1, 1, 4, 8][self.below(4)].min(bytes.len() - at);
            bytes[at..at + run].fill(value);
        }
        if self.below(6) == 0 {
            bytes.truncate(self.below(bytes.len()));
        }
    }
}

/// Runs `read` over `times` damaged copies of `file`, then over one copy for each whole 4-byte word of its first `head`
/// bytes, with that word set to its largest value.
pub fn each(file: &[u8], head: usize, times: usize, mut read: impl FnMut(&[u8])) {
    let mut noise = Noise::from(file.len() as u64);
    let mut bytes = Vec::with_capacity(file.len());
    for _ in 0..times {
        bytes.clear();
        bytes.extend_from_slice(file);
        noise.spoil(&mut bytes, head);
        read(&bytes);
    }
    for word in (0..file.len().min(head)).step_by(4).filter(|word| word + 4 <= file.len()) {
        bytes.clear();
        bytes.extend_from_slice(file);
        bytes[word..word + 4].fill(0xff);
        read(&bytes);
    }
}
