use core::fmt::Display;
use core::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, BitXor, BitXorAssign, Not, Shl, Shr, Sub};

use crate::square::Square;

pub mod prelude {
    pub use crate::bitboard::{
        ANTI_DIAGONAL_LINES, BLACK_PAWN_ATTACKERS_MASKS, Bitboard, DIAGONAL_LINES, FILE_A, FILE_H, FILE_LINES,
        KING_MASKS, KNIGHT_MASKS, PAWN_ATTACKERS_MASKS, RANKS_ATTACKS, WHITE_PAWN_ATTACKERS_MASKS,
    };
}

const fn generate_masks(offsets: &[(i8, i8)]) -> [Bitboard; 64] {
    let mut masks: [Bitboard; 64] = [Bitboard::new(0); 64];

    let mut i: usize = 0;

    while i < 64 {
        let mut mask: u64 = 0;

        let sq: Square = unsafe { Square::new_unchecked(i as u8) };
        let (row, col) = (sq.row(), sq.col());

        let mut arr_ptr: usize = 0;

        while arr_ptr < offsets.len() {
            let piece_offset: (i8, i8) = offsets[arr_ptr];
            let (delta_row, delta_col) = (row as i8 + piece_offset.0, col as i8 + piece_offset.1);

            if let Some(square) = Square::from_coords(delta_row as u8, delta_col as u8) {
                mask |= square.bitboard_mask()
            }

            arr_ptr += 1;
        }

        masks[i] = Bitboard::new(mask);

        i += 1;
    }

    masks
}

const fn generate_lines_masks(positive_offset: (i8, i8), negative_offset: (i8, i8)) -> [Bitboard; 64] {
    let mut masks: [Bitboard; 64] = [Bitboard::new(0); 64];

    let mut i: usize = 0;

    while i < 64 {
        let sq: Square = unsafe { Square::new_unchecked(i as u8) };
        let (row, col) = (sq.row(), sq.col());

        let mut mask: u64 = sq.bitboard_mask();

        let mut pos_delta_row: i8 = row as i8 + positive_offset.0;
        let mut pos_delta_col: i8 = col as i8 + positive_offset.1;

        while let Some(square) = Square::from_coords(pos_delta_row as u8, pos_delta_col as u8) {
            mask |= square.bitboard_mask();

            pos_delta_row += positive_offset.0;
            pos_delta_col += positive_offset.1;
        }

        let mut neg_delta_row: i8 = row as i8 + negative_offset.0;
        let mut neg_delta_col: i8 = col as i8 + negative_offset.1;

        while let Some(square) = Square::from_coords(neg_delta_row as u8, neg_delta_col as u8) {
            mask |= square.bitboard_mask();

            neg_delta_row += negative_offset.0;
            neg_delta_col += negative_offset.1;
        }

        masks[i] = Bitboard::new(mask);

        i += 1;
    }

    masks
}

const fn generate_ranks_attacks() -> [[u8; 8]; 256] {
    let mut masks: [[u8; 8]; 256] = [[0; 8]; 256];

    let mut rank: usize = 0;

    while rank < 256 {
        let mut slider: u8 = 0;

        while slider < 8 {
            let mut attacks: u8 = 0;

            let mut byte_ptr: u8 = slider;

            while byte_ptr > 0 {
                byte_ptr -= 1;

                let mask: u8 = 1 << byte_ptr;

                if rank as u8 & mask == 0 {
                    attacks |= mask;
                } else {
                    attacks |= mask;
                    break;
                }
            }

            byte_ptr = slider;

            while byte_ptr < 7 {
                byte_ptr += 1;

                let mask: u8 = 1 << byte_ptr;

                if rank as u8 & mask == 0 {
                    attacks |= mask;
                } else {
                    attacks |= mask;
                    break;
                }
            }

            masks[rank][slider as usize] = attacks;

            slider += 1;
        }

        rank += 1;
    }

    masks
}

const fn between_squares(from_square: Square, to_square: Square) -> Bitboard {
    let f_row: i8 = from_square.row() as i8;
    let f_col: i8 = from_square.col() as i8;
    let t_row: i8 = to_square.row() as i8;
    let t_col: i8 = to_square.col() as i8;

    let diff_row: i8 = t_row - f_row;
    let diff_col: i8 = t_col - f_col;

    let step_row: i8 = diff_row.signum();
    let step_col: i8 = diff_col.signum();
    let is_on_same_line: bool = step_row == 0 || step_col == 0 || diff_row.abs() == diff_col.abs();

    if !is_on_same_line {
        return Bitboard::new(0);
    }

    let mut bitboard: u64 = 0u64;

    let mut curr_row: i8 = f_row + step_row;
    let mut curr_col: i8 = f_col + step_col;

    while curr_row != t_row || curr_col != t_col {
        let index: u8 = (curr_row * 8 + curr_col) as u8;

        unsafe {
            bitboard |= Square::new_unchecked(index).bitboard_mask();
        }

        curr_row += step_row;
        curr_col += step_col;
    }

    Bitboard::new(bitboard)
}

pub const FILE_LINES: [Bitboard; 64] = generate_lines_masks((1, 0), (-1, 0));
pub const DIAGONAL_LINES: [Bitboard; 64] = generate_lines_masks((1, 1), (-1, -1));
pub const ANTI_DIAGONAL_LINES: [Bitboard; 64] = generate_lines_masks((-1, 1), (1, -1));

pub const RANKS_ATTACKS: [[u8; 8]; 256] = generate_ranks_attacks();

static SQUARES_BETWEEN: [[Bitboard; 64]; 64] = {
    let mut table: [[Bitboard; 64]; 64] = [[Bitboard::new(0); 64]; 64];

    let mut from: u8 = 0;

    while from < 64 {
        let mut to: u8 = 0;

        while to < 64 {
            let from_square: Square = unsafe { Square::new_unchecked(from) };
            let to_square: Square = unsafe { Square::new_unchecked(to) };

            table[from as usize][to as usize] = between_squares(from_square, to_square);

            to += 1;
        }

        from += 1;
    }

    table
};

const WHITE_PAWN_ATTACKERS_OFFSETS: [(i8, i8); 2] = [(-1, -1), (-1, 1)];
const BLACK_PAWN_ATTACKERS_OFFSETS: [(i8, i8); 2] = [(1, -1), (1, 1)];
const KNIGHT_OFFSETS: [(i8, i8); 8] = [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)];
const KING_OFFSETS: [(i8, i8); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];

pub const WHITE_PAWN_ATTACKERS_MASKS: [Bitboard; 64] = generate_masks(&WHITE_PAWN_ATTACKERS_OFFSETS);
pub const BLACK_PAWN_ATTACKERS_MASKS: [Bitboard; 64] = generate_masks(&BLACK_PAWN_ATTACKERS_OFFSETS);
pub const KNIGHT_MASKS: [Bitboard; 64] = generate_masks(&KNIGHT_OFFSETS);
pub const KING_MASKS: [Bitboard; 64] = generate_masks(&KING_OFFSETS);

pub const PAWN_ATTACKERS_MASKS: [[Bitboard; 64]; 2] = [WHITE_PAWN_ATTACKERS_MASKS, BLACK_PAWN_ATTACKERS_MASKS];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct Bitboard(u64);

impl Bitboard {
    #[inline(always)]
    pub const fn new(bitboard: u64) -> Self {
        Self(bitboard)
    }

    #[inline(always)]
    pub fn set_square(&mut self, square: Square) {
        self.0 |= square.bitboard_mask()
    }

    #[inline(always)]
    pub fn clear_square(&mut self, square: Square) {
        self.0 &= !(square.bitboard_mask())
    }

    #[inline(always)]
    pub fn without_square(self, square: Square) -> Self {
        Self(self.0 & !square.bitboard_mask())
    }

    #[inline(always)]
    pub fn contains(self, square: Square) -> bool {
        self.0 & (square.bitboard_mask()) != 0
    }

    #[inline(always)]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    #[inline(always)]
    pub fn first_square_unchecked(self) -> Square {
        unsafe { Square::new_unchecked(self.0.trailing_zeros() as u8) }
    }

    #[inline(always)]
    pub fn count_squares(self) -> u32 {
        self.0.count_ones()
    }

    #[inline(always)]
    pub fn swap_ranks(self) -> Bitboard {
        Self(self.0.swap_bytes())
    }

    #[inline(always)]
    pub fn from_rank(rank: u8) -> Bitboard {
        Self(0xFF << (rank * 8))
    }

    #[inline(always)]
    pub fn between_squares(from_square: Square, to_square: Square) -> Bitboard {
        SQUARES_BETWEEN[usize::from(from_square)][usize::from(to_square)]
    }
}

impl BitAnd for Bitboard {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for Bitboard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0
    }
}

impl BitOr for Bitboard {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for Bitboard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0
    }
}

impl Not for Bitboard {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self(!self.0)
    }
}

impl Shl<u8> for Bitboard {
    type Output = Self;

    fn shl(self, rhs: u8) -> Self::Output {
        Self(self.0 << (rhs & 63))
    }
}

impl Shr<u8> for Bitboard {
    type Output = Self;

    fn shr(self, rhs: u8) -> Self::Output {
        Self(self.0 >> (rhs & 63))
    }
}

impl BitXor for Bitboard {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self(self.0 ^ rhs.0)
    }
}

impl BitXorAssign for Bitboard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0
    }
}

impl Sub for Bitboard {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0.wrapping_sub(rhs.0))
    }
}

impl From<Bitboard> for usize {
    fn from(value: Bitboard) -> Self {
        value.0 as usize
    }
}

impl From<Square> for Bitboard {
    fn from(value: Square) -> Self {
        Self(value.bitboard_mask())
    }
}

impl Display for Bitboard {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        for row in (0..8).rev() {
            for col in 0..8 {
                let index: u8 = row * 8 + col;
                let square: Square = unsafe { Square::new_unchecked(index) };

                if self.contains(square) {
                    write!(f, "X ")?;
                } else {
                    write!(f, ". ")?;
                }
            }

            writeln!(f)?;
        }

        Ok(())
    }
}

pub struct BitboardIterator(Bitboard);

impl Iterator for BitboardIterator {
    type Item = Square;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.0.is_empty() {
            let square: Square = self.0.first_square_unchecked();
            self.0.0 &= self.0.0 - 1;

            Some(square)
        } else {
            None
        }
    }
}

impl IntoIterator for Bitboard {
    type IntoIter = BitboardIterator;
    type Item = Square;

    fn into_iter(self) -> Self::IntoIter {
        BitboardIterator(self)
    }
}

#[rustfmt::skip]
#[macro_export]
macro_rules! bitboard {
    (
        $r7_0:tt $r7_1:tt $r7_2:tt $r7_3:tt $r7_4:tt $r7_5:tt $r7_6:tt $r7_7:tt ;
        $r6_0:tt $r6_1:tt $r6_2:tt $r6_3:tt $r6_4:tt $r6_5:tt $r6_6:tt $r6_7:tt ;
        $r5_0:tt $r5_1:tt $r5_2:tt $r5_3:tt $r5_4:tt $r5_5:tt $r5_6:tt $r5_7:tt ;
        $r4_0:tt $r4_1:tt $r4_2:tt $r4_3:tt $r4_4:tt $r4_5:tt $r4_6:tt $r4_7:tt ;
        $r3_0:tt $r3_1:tt $r3_2:tt $r3_3:tt $r3_4:tt $r3_5:tt $r3_6:tt $r3_7:tt ;
        $r2_0:tt $r2_1:tt $r2_2:tt $r2_3:tt $r2_4:tt $r2_5:tt $r2_6:tt $r2_7:tt ;
        $r1_0:tt $r1_1:tt $r1_2:tt $r1_3:tt $r1_4:tt $r1_5:tt $r1_6:tt $r1_7:tt ;
        $r0_0:tt $r0_1:tt $r0_2:tt $r0_3:tt $r0_4:tt $r0_5:tt $r0_6:tt $r0_7:tt ;
    ) => {{
        let mut value: u64 = 0;

        macro_rules! parse_bit {
            (X) => { 1 };
            (.) => { 0 };
        }

        value |= (parse_bit!($r7_0) << 56) | (parse_bit!($r7_1) << 57) | (parse_bit!($r7_2) << 58) | (parse_bit!($r7_3) << 59) | (parse_bit!($r7_4) << 60) | (parse_bit!($r7_5) << 61) | (parse_bit!($r7_6) << 62) | (parse_bit!($r7_7) << 63);
        value |= (parse_bit!($r6_0) << 48) | (parse_bit!($r6_1) << 49) | (parse_bit!($r6_2) << 50) | (parse_bit!($r6_3) << 51) | (parse_bit!($r6_4) << 52) | (parse_bit!($r6_5) << 53) | (parse_bit!($r6_6) << 54) | (parse_bit!($r6_7) << 55);
        value |= (parse_bit!($r5_0) << 40) | (parse_bit!($r5_1) << 41) | (parse_bit!($r5_2) << 42) | (parse_bit!($r5_3) << 43) | (parse_bit!($r5_4) << 44) | (parse_bit!($r5_5) << 45) | (parse_bit!($r5_6) << 46) | (parse_bit!($r5_7) << 47);
        value |= (parse_bit!($r4_0) << 32) | (parse_bit!($r4_1) << 33) | (parse_bit!($r4_2) << 34) | (parse_bit!($r4_3) << 35) | (parse_bit!($r4_4) << 36) | (parse_bit!($r4_5) << 37) | (parse_bit!($r4_6) << 38) | (parse_bit!($r4_7) << 39);
        value |= (parse_bit!($r3_0) << 24) | (parse_bit!($r3_1) << 25) | (parse_bit!($r3_2) << 26) | (parse_bit!($r3_3) << 27) | (parse_bit!($r3_4) << 28) | (parse_bit!($r3_5) << 29) | (parse_bit!($r3_6) << 30) | (parse_bit!($r3_7) << 31);
        value |= (parse_bit!($r2_0) << 16) | (parse_bit!($r2_1) << 17) | (parse_bit!($r2_2) << 18) | (parse_bit!($r2_3) << 19) | (parse_bit!($r2_4) << 20) | (parse_bit!($r2_5) << 21) | (parse_bit!($r2_6) << 22) | (parse_bit!($r2_7) << 23);
        value |= (parse_bit!($r1_0) << 8)  | (parse_bit!($r1_1) << 9)  | (parse_bit!($r1_2) << 10) | (parse_bit!($r1_3) << 11) | (parse_bit!($r1_4) << 12) | (parse_bit!($r1_5) << 13) | (parse_bit!($r1_6) << 14) | (parse_bit!($r1_7) << 15);
        value |= (parse_bit!($r0_0) << 0)  | (parse_bit!($r0_1) << 1)  | (parse_bit!($r0_2) << 2)  | (parse_bit!($r0_3) << 3)  | (parse_bit!($r0_4) << 4)  | (parse_bit!($r0_5) << 5)  | (parse_bit!($r0_6) << 6)  | (parse_bit!($r0_7) << 7);

        Bitboard::new(value)
    }};
}

pub const FILE_A: Bitboard = bitboard![
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
    X . . . . . . .;
];

pub const FILE_H: Bitboard = bitboard![
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
    . . . . . . . X;
];

pub const RANK_1: Bitboard = bitboard![
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    X X X X X X X X;
];

pub const RANK_3: Bitboard = bitboard![
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    X X X X X X X X;
    . . . . . . . .;
    . . . . . . . .;
];

pub const RANK_6: Bitboard = bitboard![
    . . . . . . . .;
    . . . . . . . .;
    X X X X X X X X;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
];

pub const RANK_8: Bitboard = bitboard![
    X X X X X X X X;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
    . . . . . . . .;
];
