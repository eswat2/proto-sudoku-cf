use base64::{engine::general_purpose, Engine as _};
use serde_json::json;
use sudoku::Sudoku;
use worker::*;

const PLATFORM: &str = "cloudflare";

/// A generated puzzle and its solution, both as 81-character lines.
/// Plain Rust with no worker types, so benches/puzzle.rs can time it natively.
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

fn puzzle() -> Result<Response> {
    let p = new_puzzle();
    // Timings were dropped: Workers freezes the clock while code runs, so
    // they always read 0. Use `cargo bench` for performance numbers.
    let data = json!({
        "metrics": {
            "counts": { "blanks": p.blanks, "clues": 81 - p.blanks }
        },
        "puzzle": p.puzzle,
        "ref": general_purpose::STANDARD.encode(p.solution),
        "tag": PLATFORM
    });
    Response::from_json(&data)
}

// src/index.js does the routing and only passes on a puzzle request from the
// game page, so there's nothing to check here.
#[event(fetch)]
async fn fetch(_req: Request, _env: Env, _ctx: Context) -> Result<Response> {
    puzzle()
}
