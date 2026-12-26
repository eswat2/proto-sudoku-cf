use sudoku::Sudoku;
use wasm_bindgen::prelude::*;

/// A generated puzzle and its solution, both as 81-character lines.
/// Plain Rust with no wasm types, so benches/puzzle.rs can time it natively.
pub struct Puzzle {
    pub puzzle: String,
    pub solution: String,
    pub blanks: usize,
}

pub fn new_puzzle() -> Puzzle {
    // NOTE:  api has changed from generate_unique to generate...
    let puzzle = Sudoku::generate().to_str_line().to_string();
    let blanks = puzzle.matches('.').count();

    // NOTE:  api changed from solve_unique to solution
    let solution = Sudoku::from_str_line(&puzzle)
        .ok()
        .and_then(|s| s.solution())
        .map(|s| s.to_string())
        .unwrap_or_default();

    Puzzle { puzzle, solution, blanks }
}

/// What src/index.js calls: the puzzle's 81 characters, then the solution's 81.
#[wasm_bindgen]
pub fn puzzle_line() -> String {
    let p = new_puzzle();
    p.puzzle + &p.solution
}
