//! Checks puzzles with a deliberately simple solver that shares no code with
//! the one being tested.
use rust_sudoku_api::{bands, generate, puzzle_line, rate};

/// Counts solutions up to 2, trying the cell with the fewest options first.
fn count(g: &mut [u8; 81], found: &mut u32) {
    let mut best: Option<(usize, Vec<u8>)> = None;
    for i in (0..81).filter(|&i| g[i] == 0) {
        let sees = |j: usize| i / 9 == j / 9 || i % 9 == j % 9 || (i / 27 == j / 27 && i % 9 / 3 == j % 9 / 3);
        let options: Vec<u8> = (1..=9).filter(|&d| !(0..81).any(|j| g[j] == d && sees(j))).collect();
        if best.as_ref().is_none_or(|(_, o)| options.len() < o.len()) { best = Some((i, options)) }
    }
    let Some((i, options)) = best else { *found += 1; return };
    for d in options {
        g[i] = d;
        count(g, found);
        if *found == 2 { break }
    }
    g[i] = 0;
}
fn solutions(g: &[u8; 81]) -> u32 {
    let mut found = 0;
    count(&mut g.clone(), &mut found);
    found
}
fn solved(g: &[u8; 81]) -> bool {
    (0..9).all(|u| {
        let set = |f: &dyn Fn(usize) -> usize| (0..9).fold(0u16, |s, k| s | 1 << g[f(k)]) == 0x3fe;
        set(&|k| u * 9 + k) && set(&|k| k * 9 + u) && set(&|k| (u / 3 * 3 + k / 3) * 9 + u % 3 * 3 + k % 3)
    })
}

#[test]
fn puzzles_are_sound() {
    for seed in (0..300).chain([u64::MAX, 1 << 63, 1 << 32]) {
        let p = generate::puzzle(seed);
        assert!(solved(&p.solution), "seed {seed}: not a solved grid");
        assert!((0..81).all(|i| p.clues[i] == 0 || p.clues[i] == p.solution[i]), "seed {seed}: clue differs from the solution");
        assert!((0..81).all(|i| (p.clues[i] == 0) == (p.clues[80 - i] == 0)), "seed {seed}: not symmetric");
        assert_eq!(solutions(&p.clues), 1, "seed {seed}: more than one solution");
        for i in (0..41).filter(|&i| p.clues[i] != 0) {
            let mut fewer = p.clues;
            (fewer[i], fewer[80 - i]) = (0, 0);
            assert_eq!(solutions(&fewer), 2, "seed {seed}: clue {i} isn't needed");
        }
    }
}

#[test]
fn the_solver_counts_correctly() {
    assert_eq!(bands::run(&[0; 81], 2).found, 2);
    let mut twice = [0; 81];
    (twice[0], twice[1]) = (5, 5);
    assert_eq!(bands::run(&twice, 2).found, 0);
    for seed in 0..200 {
        let p = generate::puzzle(seed);
        let a = bands::run(&p.clues, 2);
        assert_eq!((a.found, a.first), (1, p.solution));
        // One clue fewer, then one clue wrong.
        let i = (0..81).cycle().skip(seed as usize).find(|&i| p.clues[i] != 0).unwrap();
        let mut q = p.clues;
        q[i] = 0;
        assert_eq!(bands::run(&q, 2).found, solutions(&q));
        q[i] = p.solution[i] % 9 + 1;
        let ok = (0..81).all(|j| j == i || q[j] != q[i] || !(i / 9 == j / 9 || i % 9 == j % 9 || (i / 27 == j / 27 && i % 9 / 3 == j % 9 / 3)));
        assert_eq!(bands::run(&q, 2).found, if ok { solutions(&q) } else { 0 });
    }
}

/// Seeds must keep giving the same puzzle, or saved links would break.
#[test]
fn a_seed_never_changes() {
    assert_eq!(puzzle_line(42), concat!(
        "..35..4..5.12.6.3...47.8.....8....6.2.7...1.8.6....3.....4.38...1.8.72.4..5..16..",
        "723519486581246739694738521158374962237695148469182357972463815316857294845921673", "0"));
}

fn level(puzzle: &str) -> u8 {
    let mut clues = [0u8; 81];
    for (i, c) in puzzle.bytes().enumerate() { if c != b'.' { clues[i] = c - b'0' } }
    rate::rate(&clues)
}

#[test]
fn known_puzzles_get_their_level() {
    // One from each level, rated by a separate grader too.
    assert_eq!(level("..19.537....6..4.2.....4...5.416.7.............9.731.8...3.....9.8..6....734.15.."), rate::EASY);
    assert_eq!(level(".98..6.....78.1.4.......2...7.2...9.3.5.4.8.7.8...7.3...3.......2.9.31.....5..36."), rate::MEDIUM);
    assert_eq!(level("9....8.16...2..7.....6..4.9..981....1.4...8.2....326..4.6..5.....5..7...89.1....5"), rate::HARD);
    assert_eq!(level("....4.3.54.5..61...1.....6.7...649.....831.....872...6.6.....3...76..5.11.2.5...."), rate::EXPERT);
    // A well-known very hard one, "AI Escargot".
    assert_eq!(level("1....7.9..3..2...8..96..5....53..9...1..8...26....4...3......1..4......7..7...3.."), rate::EXPERT);
}

/// Turning a puzzle on its side, swapping its bands or renaming its digits
/// doesn't make it any harder.
#[test]
fn a_level_survives_shuffling() {
    for seed in 0..2000 {
        let p = generate::puzzle(seed).clues;
        let mut q = [0u8; 81];
        for i in 0..81 {
            let (row, column) = ((i % 9 + 3) % 9, i / 9);
            q[row * 9 + column] = if p[i] == 0 { 0 } else { p[i] % 9 + 1 };
        }
        assert_eq!(rate::rate(&p), rate::rate(&q), "seed {seed}");
    }
}
