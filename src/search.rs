use std::fmt::Display;
use std::time::Instant;

use primitive_buffer::{Buffer, buf};

use crate::board::ChessBoard;
use crate::eval::{ClassicEval, Evaluable};
use crate::piece_move::Move;
use crate::transposition_table::{Bound, TTEntry, TranspositionTable};

fn mate_to_tt(score: i32, ply: u8) -> i32 {
    if score >= MATE_SCORE - MAX_PLY as i32 {
        score + ply as i32
    } else if score <= -(MATE_SCORE - MAX_PLY as i32) {
        score - ply as i32
    } else {
        score
    }
}

fn mate_from_tt(score: i32, ply: u8) -> i32 {
    if score >= MATE_SCORE - MAX_PLY as i32 {
        score - ply as i32
    } else if score <= -(MATE_SCORE - MAX_PLY as i32) {
        score + ply as i32
    } else {
        score
    }
}

const INFINITY: i32 = 64_000;
const MATE_SCORE: i32 = 32_000;
const MAX_PLY: u8 = 128;

pub enum Score {
    Centipawns(i32),
    Mate(i32),
}

impl From<i32> for Score {
    fn from(score: i32) -> Self {
        if score.abs() >= MATE_SCORE - MAX_PLY as i32 {
            Score::Mate((MATE_SCORE - score.abs() + 1) / 2 * score.signum())
        } else {
            Score::Centipawns(score)
        }
    }
}

impl Display for Score {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Score::Centipawns(cp) => write!(f, "cp {cp}"),
            Score::Mate(moves) => write!(f, "mate {moves}"),
        }
    }
}

pub struct SearchInfo {
    pub nodes: u64,
    pub depth: u8,
    pub best_score: Score,
}

pub struct Search<'a> {
    transposition_table: &'a mut TranspositionTable,
    nodes: u64,
    time_budget: u32,
    start: Instant,
    stopped: bool,
    search_info: SearchInfo,
}

impl<'a> Search<'a> {
    pub fn new(tt: &'a mut TranspositionTable) -> Self {
        Self {
            transposition_table: tt,
            nodes: 0,
            time_budget: 0,
            start: Instant::now(),
            stopped: false,
            search_info: SearchInfo {
                nodes: 0,
                depth: 0,
                best_score: Score::Centipawns(0),
            },
        }
    }

    pub fn find_best_move<F: FnMut(&SearchInfo)>(
        &mut self,
        board: &mut ChessBoard,
        max_depth: u8,
        time_budget: u32,
        mut on_depth: F,
    ) -> Option<Move> {
        self.start = Instant::now();
        self.time_budget = time_budget;

        let mut moves: Buffer<Move, 256> = buf![];
        board.generate_legal_moves(board.current_turn(), &mut moves);

        let mut best_move: Option<Move> = None;

        'deepening: for d in 1..=max_depth {
            let best_move_index: Option<usize> = best_move.and_then(|bm| moves.iter().position(|&m| m == bm));

            if let Some(i) = best_move_index {
                moves.swap(0, i);
            }

            let mut best_score: i32 = i32::MIN;
            let mut alpha: i32 = -INFINITY;

            for mv in moves {
                board.make_move(mv);
                let maybe_score: Option<i32> = self.alpha_beta(board, d - 1, 1, -INFINITY, -alpha);
                board.unmake_move();

                let Some(score) = maybe_score.map(|s| -s) else {
                    break 'deepening;
                };

                if score > best_score {
                    best_score = score;
                    best_move = Some(mv);
                }

                alpha = score.max(alpha);

                self.search_info.nodes = self.nodes;
                self.search_info.depth = d;
            }

            self.search_info.best_score = best_score.into();

            on_depth(&self.search_info)
        }

        best_move
    }

    fn should_stop(&mut self) -> bool {
        let elapsed_ms: u128 = self.start.elapsed().as_millis();

        if self.nodes.is_multiple_of(2048) && elapsed_ms >= self.time_budget as u128 {
            self.stopped = true;
        }

        self.stopped
    }

    fn alpha_beta(&mut self, board: &mut ChessBoard, depth: u8, ply: u8, mut alpha: i32, mut beta: i32) -> Option<i32> {
        self.nodes += 1;

        if self.should_stop() {
            return None;
        }

        if board.fifty_move_counter() >= 100 || board.is_repetition() {
            return Some(0);
        }

        if depth == 0 {
            return Some(ClassicEval::eval(board));
        }

        let alpha_original: i32 = alpha;

        let mut moves: Buffer<Move, 256> = buf![];
        board.generate_legal_moves(board.current_turn(), &mut moves);

        if moves.is_empty() {
            return if board.is_in_check(board.current_turn()) {
                Some(-MATE_SCORE + ply as i32)
            } else {
                Some(0)
            };
        }

        if let Some(entry) = self.transposition_table.probe(board.hash()) {
            if entry.depth >= depth {
                let score: i32 = mate_from_tt(entry.score, ply);

                match entry.bound {
                    Some(Bound::Lower) => alpha = alpha.max(score),
                    Some(Bound::Upper) => beta = beta.min(score),
                    None => {
                        return Some(score);
                    }
                }

                if alpha >= beta {
                    return Some(score);
                }
            }

            let best_move_index: Option<usize> = entry.best_move.and_then(|bm| moves.iter().position(|&m| m == bm));

            if let Some(i) = best_move_index {
                moves.swap(0, i);
            }
        }

        let mut best_score: i32 = -INFINITY;
        let mut best_move: Option<Move> = None;

        for mv in moves {
            board.make_move(mv);
            let maybe_score: Option<i32> = self.alpha_beta(board, depth - 1, ply + 1, -beta, -alpha);
            board.unmake_move();

            let score: i32 = -maybe_score?;

            if score > best_score {
                best_score = score;
                best_move = Some(mv);
            }

            alpha = best_score.max(alpha);

            if alpha >= beta {
                break;
            }
        }

        let bound: Option<Bound> = if best_score <= alpha_original {
            Some(Bound::Upper)
        } else if best_score >= beta {
            Some(Bound::Lower)
        } else {
            None
        };

        let entry: TTEntry = TTEntry::new(
            board.hash(),
            depth,
            bound,
            mate_to_tt(best_score, ply),
            if bound == Some(Bound::Upper) { None } else { best_move },
        );

        self.transposition_table[board.hash()] = entry;

        Some(best_score)
    }
}
