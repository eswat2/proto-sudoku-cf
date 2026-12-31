//! The solver. Each digit has one 27-bit mask per band (three rows), so each
//! operation covers 27 cells. The layout is the well-known one from JCZSolve;
//! the rules and tables here are our own. Twin: ../blood/bands.blood
//!
//! The main rule: in a band, a digit goes in three "minirows" (three cells in
//! one row and one box), one per row and one per box. That is a permutation,
//! and there are only six. The same is true of the digit's columns in a stack
//! of three boxes. So one table answers both: given the spots still possible,
//! which are part of some permutation? Everything else goes. This finds hidden
//! singles in boxes and columns, and locked candidates, all at once.
#![forbid(unsafe_code)]

const ALL: u32 = 0x7ff_ffff;
const ROW: u32 = 0x1ff;
/// One copy of a 9-bit row in each of a band's three rows.
const THREE_ROWS: u32 = 0x40201;

/// For 9 spots (3 rows of 3), those that belong to a permutation; 0 if none do.
const fn permutation_table() -> [u16; 512] {
    let perms = [0o421u16, 0o241, 0o412, 0o142, 0o214, 0o124];
    let mut t = [0u16; 512];
    let mut spots = 0;
    while spots < 512 {
        let mut i = 0;
        while i < 6 {
            if spots as u16 & perms[i] == perms[i] { t[spots] |= perms[i] }
            i += 1;
        }
        spots += 1;
    }
    t
}
/// The same answer as a mask over a band's 27 cells, 3 cells to each minirow.
const fn band_table() -> [u32; 512] {
    let t = permutation_table();
    let mut wide = [0u32; 512];
    let mut spots = 0;
    while spots < 512 {
        let mut i = 0;
        while i < 9 {
            if t[spots] >> i & 1 == 1 { wide[spots] |= 7 << (3 * i) }
            i += 1;
        }
        spots += 1;
    }
    wide
}
/// For 9 minirows, the rows of the band where only one is left.
const fn lone_table() -> [u32; 512] {
    let mut t = [0u32; 512];
    let mut spots = 0;
    while spots < 512 {
        let mut r = 0;
        while r < 3 {
            let row = spots >> (3 * r) & 7;
            if row == 1 || row == 2 || row == 4 { t[spots] |= ROW << (9 * r) }
            r += 1;
        }
        spots += 1;
    }
    t
}
static PERMUTATIONS: [u16; 512] = permutation_table();
static BANDS: [u32; 512] = band_table();
static LONE: [u32; 512] = lone_table();

/// Copied before each guess, so there is nothing to undo.
#[derive(Clone, Copy)]
struct Board {
    /// Where each digit can still go, by digit and band.
    spots: [[u32; 3]; 9],
    /// Cells already settled, by band.
    settled: [u32; 3],
    /// Cells with exactly two digits left, by band, as of the last full look.
    pairs: [u32; 3],
    /// Digits whose spots changed since they were last looked at.
    changed: u16,
}

pub struct Answer {
    limit: u32,
    pub found: u32,
    pub guesses: u64,
    /// The first solution, once `found` is at least 1.
    pub first: [u8; 81],
}

/// Which of a band's 9 minirows have any spot at all.
#[inline(always)]
fn minirows(m: u32) -> usize {
    let any = (m | m >> 1 | m >> 2) & 0o111_111_111;
    let packed = (any | any >> 2 | any >> 4) & 0o007_007_007;
    ((packed | packed >> 6 | packed >> 12) & 0x1ff) as usize
}

/// The cells that are the only spot left in their row.
#[inline(always)]
fn alone(m: u32) -> u32 {
    let (a, b, c) = (m & 0o111_111_111, m >> 1 & 0o111_111_111, m >> 2 & 0o111_111_111);
    let one = (a ^ b ^ c) & !(a & b & c);
    m & one * 7 & LONE[minirows(m)]
}

/// Removes every spot for one digit that no valid arrangement uses.
#[inline(always)]
fn narrow(s: &mut [u32; 3]) -> bool {
    loop {
        let mut cols = [0u32; 3];
        for k in 0..3 {
            let m = s[k] & BANDS[minirows(s[k])];
            if m == 0 { return false }
            s[k] = m;
            cols[k] = (m | m >> 9 | m >> 18) & ROW;
        }
        let mut keep = [0u32; 3];
        for stack in [0, 3, 6] {
            let spots = (cols[0] >> stack & 7) | (cols[1] >> stack & 7) << 3 | (cols[2] >> stack & 7) << 6;
            let good = PERMUTATIONS[spots as usize & 511] as u32;
            if good == 0 { return false }
            keep[0] |= (good & 7) << stack;
            keep[1] |= (good >> 3 & 7) << stack;
            keep[2] |= (good >> 6) << stack;
        }
        if keep == cols { return true }
        for k in 0..3 { s[k] &= keep[k] * THREE_ROWS }
    }
}

/// Makes `digit` the only choice for its row at `cell` (a bit in band `k`).
#[inline(always)]
fn choose(b: &mut Board, digit: usize, k: usize, cell: u32) {
    let row = if cell < 1 << 9 { ROW } else if cell < 1 << 18 { ROW << 9 } else { ROW << 18 };
    b.spots[digit][k] &= !row | cell;
    b.changed |= 1 << digit;
}

/// Applies every rule until nothing changes. False if the board can't be solved.
fn settle(b: &mut Board) -> bool {
    loop {
        // Take the digits in turn, so that changes pile up between visits.
        while b.changed != 0 {
            let mut turn = b.changed;
            while turn != 0 {
                let d = turn.trailing_zeros() as usize;
                turn &= turn - 1;
                if d >= 9 { return false }
                let mut s = b.spots[d];
                if !narrow(&mut s) { return false }
                b.spots[d] = s;
                // A row with one spot left is settled: no other digit goes there.
                let mut changed = b.changed;
                let mut fresh = [0u32; 3];
                for k in 0..3 {
                    fresh[k] = alone(s[k]) & !b.settled[k];
                    b.settled[k] |= fresh[k];
                }
                if fresh[0] | fresh[1] | fresh[2] != 0 {
                    for e in 0..9 {
                        let mut hit = 0;
                        for k in 0..3 {
                            let h = b.spots[e][k] & fresh[k];
                            b.spots[e][k] ^= h;
                            hit |= h;
                        }
                        changed |= ((hit != 0) as u16) << e;
                    }
                    b.spots[d] = s;
                }
                b.changed = changed & !(1 << d);
            }
        }

        // Cells with only one digit left.
        for k in 0..3 {
            if b.settled[k] == ALL {
                b.pairs[k] = 0;
                continue;
            }
            let mut once = 0;
            let mut twice = 0;
            let mut more = 0;
            for d in 0..9 {
                let m = b.spots[d][k];
                more |= twice & m;
                twice |= once & m;
                once |= m;
            }
            if once != ALL { return false }
            b.pairs[k] = twice & !more;
            let mut single = once & !twice & !b.settled[k];
            while single != 0 {
                let cell = single & single.wrapping_neg();
                single ^= cell;
                for d in 0..9 {
                    if b.spots[d][k] & cell != 0 { choose(b, d, k, cell) }
                }
            }
        }
        if b.changed == 0 { return true }
    }
}

/// A cell to guess: one with two digits left if there is one, else the fewest.
fn tightest(b: &Board) -> (usize, u32) {
    for k in 0..3 {
        if b.pairs[k] != 0 { return (k, b.pairs[k] & b.pairs[k].wrapping_neg()) }
    }
    let mut best = (0, 0);
    let mut fewest = 10;
    for k in 0..3 {
        let mut cells = ALL & !b.settled[k];
        while cells != 0 {
            let cell = cells & cells.wrapping_neg();
            cells ^= cell;
            let mut n = 0;
            for d in 0..9 { n += (b.spots[d][k] & cell != 0) as u32 }
            if n < fewest {
                fewest = n;
                best = (k, cell);
            }
        }
    }
    best
}

fn search(b: &mut Board, a: &mut Answer) {
    while settle(b) {
        if b.settled[0] & b.settled[1] & b.settled[2] == ALL {
            if a.found == 0 {
                for d in 0..9 {
                    for k in 0..3 {
                        let mut m = b.spots[d][k];
                        while m != 0 {
                            a.first[(27 * k + m.trailing_zeros() as usize) % 81] = d as u8 + 1;
                            m &= m - 1;
                        }
                    }
                }
            }
            a.found += 1;
            return;
        }
        // Try one digit there. If that isn't the end of it, rule the digit out.
        let (k, cell) = tightest(b);
        let mut d = 0;
        while d < 8 && b.spots[d][k] & cell == 0 { d += 1 }
        a.guesses += 1;
        let mut next = *b;
        choose(&mut next, d, k, cell);
        search(&mut next, a);
        if a.found == a.limit { return }
        b.spots[d][k] ^= cell;
        b.changed |= 1 << d;
    }
}

/// Counts solutions to a puzzle (81 bytes, 0 = blank), up to `limit`.
pub fn run(p: &[u8], limit: u32) -> Answer {
    let mut a = Answer { limit, found: 0, guesses: 0, first: [0; 81] };
    let mut b = Board { spots: [[ALL; 3]; 9], settled: [0; 3], pairs: [0; 3], changed: 0x1ff };
    // Blanks go in row 0 of the table, which saves a branch per cell.
    let mut clues = [[0u32; 3]; 10];
    for k in 0..3 {
        for i in 0..27 { clues[p[27 * k + i] as usize][k] |= 1 << i }
    }
    // A clue's cell is closed to other digits, and its row to other cells.
    for d in 0..9 {
        for k in 0..3 {
            let mine = clues[d + 1][k];
            let mut m = clues[0][k] | mine;
            for r in 0..3 {
                let row = ROW << (9 * r);
                let c = mine & row;
                if c != 0 {
                    if c & (c - 1) != 0 { return a }
                    m &= !row | c;
                }
            }
            b.spots[d][k] = m;
        }
    }
    search(&mut b, &mut a);
    a
}
