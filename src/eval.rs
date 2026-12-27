pub mod eval_weights;

use crate::bitboard::Bitboard;
use crate::board::ChessBoard;
use crate::eval::eval_weights::{endgame, middlegame};
use crate::piece::{Color, Kind, Piece};

const PIECE_PHASE: [i32; 6] = [0, 1, 1, 2, 4, 0];
const MAX_PHASE: i32 = 24;

pub trait Evaluable {
    fn eval(board: &ChessBoard) -> i32;
}

pub struct ClassicEval;

impl Evaluable for ClassicEval {
    fn eval(board: &ChessBoard) -> i32 {
        let mut phase: i32 = 0;
        let mut middlegame_score: i32 = 0;
        let mut endgame_score: i32 = 0;

        for color in Color::ALL_COLORS {
            for kind in Kind::ALL_KINDS {
                let piece_bitboard: Bitboard = board.bitboard(Piece::new(color, kind));
                let piece_count: i32 = piece_bitboard.count_squares() as i32;

                phase += piece_count * PIECE_PHASE[kind as usize];
                let middlegame_material_value: i32 = piece_count * middlegame::PIECE_VALUES[kind as usize];
                let endgame_material_value: i32 = piece_count * endgame::PIECE_VALUES[kind as usize];

                let (sign, flip) = match color {
                    Color::White => (1, 0),
                    Color::Black => (-1, 56),
                };

                middlegame_score += middlegame_material_value * sign;
                endgame_score += endgame_material_value * sign;

                for sq in piece_bitboard {
                    middlegame_score += middlegame::PIECE_SQUARE_TABLES[kind as usize][usize::from(sq) ^ flip] * sign;
                    endgame_score += endgame::PIECE_SQUARE_TABLES[kind as usize][usize::from(sq) ^ flip] * sign;
                }
            }
        }

        phase = phase.min(MAX_PHASE);

        let score: i32 = (middlegame_score * phase + endgame_score * (MAX_PHASE - phase)) / MAX_PHASE;

        match board.current_turn() {
            Color::White => score,
            Color::Black => -score,
        }
    }
}
