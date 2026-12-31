//! Makes a puzzle from a 64-bit seed: fill a blank grid at random, then
//! remove clues in pairs, half a turn apart, while one solution remains. The
//! same seed gives the same puzzle in both languages.
//! Twin: ../blood/generate.blood
#![forbid(unsafe_code)]

use crate::board::{fill_singles, place, tightest, Board, BLANK};

/// SplitMix64.
pub struct Random(u64);
impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// A number from 0 up to, but not including, `n`.
    fn below(&mut self, n: u64) -> u64 {
        ((self.next() >> 32) * n) >> 32
    }
}

/// Completes the board, trying digits in random order.
fn fill(b: &mut Board, r: &mut Random) -> bool {
    if !fill_singles(b) { return false }
    if b.left == 0 { return true }
    let cell = tightest(b);
    let mut options = b.options[cell];
    while options != 0 {
        let mut m = options;
        for _ in 0..r.below(options.count_ones() as u64) { m &= m - 1 }
        let bit = m & m.wrapping_neg();
        options ^= bit;
        let mut next = *b;
        place(&mut next, cell, bit);
        if fill(&mut next, r) {
            *b = next;
            return true;
        }
    }
    false
}

pub struct Puzzle {
    pub clues: [u8; 81],
    pub solution: [u8; 81],
}

pub fn puzzle(seed: u64) -> Puzzle {
    let mut r = Random(seed);
    let mut b = BLANK;
    fill(&mut b, &mut r);
    let solution = b.grid;
    let mut clues = solution;

    // Cells 0-40, shuffled. Each stands for itself and its partner, 80 - cell.
    let mut order = [0u8; 41];
    for i in 0..41 { order[i] = i as u8 }
    for i in 0..40 {
        let j = i + r.below(41 - i as u64) as usize;
        order.swap(i, j);
    }

    for i in 0..41 {
        let a = order[i] as usize;
        clues[a] = 0;
        clues[80 - a] = 0;
        if crate::bands::run(&clues, 2).found != 1 {
            clues[a] = solution[a];
            clues[80 - a] = solution[80 - a];
        }
    }
    Puzzle { clues, solution }
}
