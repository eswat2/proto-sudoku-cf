//! Native timings for puzzle generation and solving.
//! Workers can't measure these (its clock is frozen while code runs), so
//! run `cargo bench` locally instead. Native is typically about 1.5x faster
//! than the wasm32 build that Workers runs.

use criterion::{criterion_group, criterion_main, Criterion};
use rust_sudoku_api::{bands, generate::puzzle, puzzle_line, rate::rate};
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    // Seeds from 0 up, so the average covers a spread of difficulties and
    // every run times the same puzzles.
    let puzzles: Vec<_> = (0..1000).map(|seed| puzzle(seed).clues).collect();
    let mut each = puzzles.iter().cycle();
    c.bench_function("solve", |b| b.iter(|| black_box(bands::run(black_box(each.next().unwrap()), 1).found)));

    let mut each = puzzles.iter().cycle();
    c.bench_function("rate", |b| b.iter(|| black_box(rate(black_box(each.next().unwrap())))));

    // The whole /api/puzzle path minus JSON and HTTP.
    let mut seeds = (0..1000).cycle();
    c.bench_function("puzzle_line", |b| b.iter(|| black_box(puzzle_line(seeds.next().unwrap()))));
}

criterion_group!(benches, bench);
criterion_main!(benches);
