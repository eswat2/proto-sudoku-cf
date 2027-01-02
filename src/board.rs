//! A board that fills in what must follow. After each digit it fills every cell
//! with only one option (a naked single) and every digit with only one place
//! left in a row, column or box (a hidden single). Twin: ../blood/board.blood
#![forbid(unsafe_code)]

pub const ALL: u16 = 0x1ff;

/// The 9 cells of each row (0-8), column (9-17) and box (18-26).
const fn unit_table() -> [[u8; 9]; 27] {
    let mut t = [[0u8; 9]; 27];
    let mut u = 0;
    while u < 9 {
        let mut k = 0;
        while k < 9 {
            t[u][k] = (u * 9 + k) as u8;
            t[9 + u][k] = (k * 9 + u) as u8;
            t[18 + u][k] = ((u / 3 * 3 + k / 3) * 9 + u % 3 * 3 + k % 3) as u8;
            k += 1;
        }
        u += 1;
    }
    t
}
/// The 20 other cells that share a row, column or box with each cell.
const fn peer_table() -> [[u8; 20]; 81] {
    let mut t = [[0u8; 20]; 81];
    let mut a = 0;
    while a < 81 {
        let mut n = 0;
        let mut b = 0;
        while b < 81 {
            let same = a / 9 == b / 9 || a % 9 == b % 9 || (a / 27 == b / 27 && a % 9 / 3 == b % 9 / 3);
            if same && a != b { t[a][n] = b as u8; n += 1 }
            b += 1;
        }
        a += 1;
    }
    t
}
pub static UNITS: [[u8; 9]; 27] = unit_table();
pub static PEERS: [[u8; 20]; 81] = peer_table();

/// Copied before each guess, so there is nothing to undo.
#[derive(Clone, Copy)]
pub struct Board {
    /// Digits still possible in each empty cell; 0 once a cell is filled.
    pub options: [u16; 81],
    /// Digits already placed in each unit.
    used: [u16; 27],
    pub grid: [u8; 81],
    pub left: u32,
}

pub const BLANK: Board = Board { options: [ALL; 81], used: [0; 27], grid: [0; 81], left: 81 };

pub fn place(b: &mut Board, cell: usize, bit: u16) {
    b.grid[cell] = bit.trailing_zeros() as u8 + 1;
    b.options[cell] = 0;
    b.left -= 1;
    b.used[cell / 9] |= bit;
    b.used[9 + cell % 9] |= bit;
    b.used[18 + cell / 27 * 3 + cell % 9 / 3] |= bit;
    for &p in &PEERS[cell] { b.options[p as usize] &= !bit }
}

/// Fills singles until there are none left. False if the board can't be solved.
pub fn fill_singles(b: &mut Board) -> bool {
    loop {
        let before = b.left;

        for cell in 0..81 {
            if b.grid[cell] == 0 {
                let m = b.options[cell];
                if m == 0 { return false }
                if m & (m - 1) == 0 { place(b, cell, m) }
            }
        }

        for u in 0..27 {
            let mut once = 0u16;
            let mut twice = 0u16;
            for &c in &UNITS[u] {
                let m = b.options[c as usize];
                twice |= once & m;
                once |= m;
            }
            if once | b.used[u] != ALL { return false }
            let mut single = once & !twice;
            while single != 0 {
                let bit = single & single.wrapping_neg();
                single ^= bit;
                let mut k = 0;
                while k < 9 && b.options[UNITS[u][k] as usize] & bit == 0 { k += 1 }
                // Gone: its only cell was just filled with another digit.
                if k == 9 { return false }
                place(b, UNITS[u][k] as usize, bit);
            }
        }

        if b.left == before { return true }
    }
}

/// The empty cell with the fewest options.
pub fn tightest(b: &Board) -> usize {
    let mut best = 0;
    let mut fewest = 10;
    for cell in 0..81 {
        if b.grid[cell] == 0 {
            let n = b.options[cell].count_ones();
            if n < fewest {
                best = cell;
                fewest = n;
                if n == 2 { break }
            }
        }
    }
    best
}
