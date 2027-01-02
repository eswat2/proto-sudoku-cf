//! Rates a puzzle by the hardest step a person needs to solve it: always take
//! the easiest step there is, and remember the hardest one taken. The seed
//! isn't involved, and nothing here changes the puzzle.
//! Twin: ../blood/rate.blood
#![forbid(unsafe_code)]

use crate::board::{fill_singles, place, Board, ALL, BLANK, PEERS, UNITS};

/// Singles are enough.
pub const EASY: u8 = 0;
/// Needs locked digits, pairs or triples.
pub const MEDIUM: u8 = 1;
/// Needs an X-Wing, a Swordfish, an XY-Wing or a quad.
pub const HARD: u8 = 2;
/// Needs something that isn't looked for here.
pub const EXPERT: u8 = 3;

/// Where each digit can still go in each unit: a bit for each of its 9 cells.
type Places = [[u16; 9]; 27];

pub fn rate(clues: &[u8; 81]) -> u8 {
    let mut b = BLANK;
    for cell in 0..81 {
        if clues[cell] != 0 { place(&mut b, cell, 1 << (clues[cell] - 1)) }
    }
    let mut level = EASY;
    loop {
        if !fill_singles(&mut b) { return EXPERT }
        if b.left == 0 { return level }
        let p = places(&b);
        if medium(&mut b, &p) {
            if level == EASY { level = MEDIUM }
        } else if hard(&mut b, &p) {
            level = HARD;
        } else {
            return EXPERT;
        }
    }
}

fn places(b: &Board) -> Places {
    let mut p = [[0u16; 9]; 27];
    for u in 0..27 {
        for k in 0..9 {
            let mut m = b.options[UNITS[u][k] as usize];
            while m != 0 {
                p[u][m.trailing_zeros() as usize] |= 1 << k;
                m &= m - 1;
            }
        }
    }
    p
}

/// Rules digits out of a cell. True if any of them was still possible.
fn cut(b: &mut Board, cell: usize, digits: u16) -> bool {
    let hit = b.options[cell] & digits != 0;
    b.options[cell] &= !digits;
    hit
}

fn medium(b: &mut Board, p: &Places) -> bool {
    let mut hit = locked(b, p);
    hit |= subsets(b, p, 2);
    hit |= subsets(b, p, 3);
    hit
}

fn hard(b: &mut Board, p: &Places) -> bool {
    let mut hit = fish(b, p, 2);
    hit |= fish(b, p, 3);
    hit |= wings(b);
    hit |= subsets(b, p, 4);
    hit
}

fn has(set: u16, k: usize) -> bool {
    set >> k & 1 == 1
}

fn within(cell: usize, unit: usize) -> bool {
    if unit < 9 { cell / 9 == unit }
    else if unit < 18 { cell % 9 == unit - 9 }
    else { cell / 27 * 3 + cell % 9 / 3 == unit - 18 }
}

/// A digit's places in one unit all lie in another unit too, so it can't go
/// anywhere else in that one.
fn locked(b: &mut Board, p: &Places) -> bool {
    let mut hit = false;
    for u in 0..27 {
        for d in 0..9 {
            let m = p[u][d];
            if m == 0 || m.count_ones() > 3 { continue }
            let first = UNITS[u][m.trailing_zeros() as usize] as usize;
            for other in [first / 9, 9 + first % 9, 18 + first / 27 * 3 + first % 9 / 3] {
                if other == u { continue }
                let mut all = true;
                for k in 0..9 {
                    if has(m, k) && !within(UNITS[u][k] as usize, other) { all = false }
                }
                if !all { continue }
                for k in 0..9 {
                    let cell = UNITS[other][k] as usize;
                    if !within(cell, u) { hit |= cut(b, cell, 1 << d) }
                }
            }
        }
    }
    hit
}

/// `size` of the 9 sets, as bits in `chosen`, that have only `size` members
/// between them, listed in `members`. Both are 0 if there are none.
#[derive(Clone, Copy)]
struct Subset { chosen: u16, members: u16 }

/// Finds a subset whose members also turn up in the other sets. Cells and their
/// digits, digits and their cells, and lines and their crossings all fit this.
fn subset(sets: &[u16; 9], size: u32, from: usize, s: Subset) -> Subset {
    const NONE: Subset = Subset { chosen: 0, members: 0 };
    if s.chosen.count_ones() == size {
        if s.members.count_ones() != size { return NONE }
        for k in 0..9 {
            if !has(s.chosen, k) && sets[k] & s.members != 0 { return s }
        }
        return NONE;
    }
    for k in from..9 {
        let members = s.members | sets[k];
        if sets[k] == 0 || members.count_ones() > size { continue }
        let found = subset(sets, size, k + 1, Subset { chosen: s.chosen | 1 << k, members });
        if found.chosen != 0 { return found }
    }
    NONE
}

/// Pairs, triples and quads, naked and hidden.
fn subsets(b: &mut Board, p: &Places, size: u32) -> bool {
    let mut hit = false;
    for u in 0..27 {
        let mut cells = [0u16; 9];
        for k in 0..9 { cells[k] = b.options[UNITS[u][k] as usize] }
        let naked = subset(&cells, size, 0, Subset { chosen: 0, members: 0 });
        let hidden = subset(&p[u], size, 0, Subset { chosen: 0, members: 0 });
        for k in 0..9 {
            let cell = UNITS[u][k] as usize;
            if !has(naked.chosen, k) { hit |= cut(b, cell, naked.members) }
            if has(hidden.members, k) { hit |= cut(b, cell, ALL & !hidden.chosen) }
        }
    }
    hit
}

/// X-Wing (2) and Swordfish (3): a digit's places in `size` rows fall in only
/// `size` columns, so it can't be anywhere else in those columns. Or the
/// other way round.
fn fish(b: &mut Board, p: &Places, size: u32) -> bool {
    let mut hit = false;
    for d in 0..9 {
        for across in [false, true] {
            let mut lines = [0u16; 9];
            for k in 0..9 { lines[k] = p[if across { 9 + k } else { k }][d] }
            let s = subset(&lines, size, 0, Subset { chosen: 0, members: 0 });
            if s.chosen == 0 { continue }
            for i in 0..9 {
                for j in 0..9 {
                    if !has(s.chosen, i) && has(s.members, j) {
                        hit |= cut(b, if across { j * 9 + i } else { i * 9 + j }, 1 << d);
                    }
                }
            }
        }
    }
    hit
}

/// XY-Wing: a cell with digits x and y sees one with x and z and one with y and
/// z. One of those two must be z, so a cell that sees both can't be.
fn wings(b: &mut Board) -> bool {
    let mut hit = false;
    for pivot in 0..81 {
        let xy = b.options[pivot];
        if xy.count_ones() != 2 { continue }
        for i in 0..20 {
            let one = PEERS[pivot][i] as usize;
            let xz = b.options[one];
            if xz.count_ones() != 2 || (xz & xy).count_ones() != 1 { continue }
            let z = xz & !xy;
            for j in i + 1..20 {
                let two = PEERS[pivot][j] as usize;
                if b.options[two] != (xy & !xz | z) { continue }
                for &cell in &PEERS[one] {
                    let cell = cell as usize;
                    let sees = cell != two
                        && (cell / 9 == two / 9 || cell % 9 == two % 9 || within(cell, 18 + two / 27 * 3 + two % 9 / 3));
                    if sees { hit |= cut(b, cell, z) }
                }
            }
        }
    }
    hit
}
