//! Makes sudoku puzzles. Our own generator and solver, with no sudoku library.
//! The same code in another language is in ../blood; a seed gives the same
//! puzzle in both.

pub mod bands;
pub mod board;
pub mod generate;
pub mod rate;

use wasm_bindgen::prelude::*;

/// What src/index.js calls: the puzzle's 81 characters ('.' for a blank),
/// the solution's 81, then its level, 0 to 3 (see rate.rs). JavaScript supplies
/// the random seed.
#[wasm_bindgen]
pub fn puzzle_line(seed: u64) -> String {
    let p = generate::puzzle(seed);
    let clues = p.clues.iter().map(|&d| if d == 0 { '.' } else { (b'0' + d) as char });
    let level = (b'0' + rate::rate(&p.clues)) as char;
    clues.chain(p.solution.iter().map(|&d| (b'0' + d) as char)).chain([level]).collect()
}
