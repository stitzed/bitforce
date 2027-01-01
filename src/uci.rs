use std::io::{self, Write};
use std::str::FromStr;
use std::time::{Duration, Instant};

use bitforce::board::ChessBoard;
use bitforce::perft::perft_divide;
use bitforce::piece::{Color, Kind};
use bitforce::piece_move::Move;
use bitforce::search::Search;
use bitforce::square::Square;
use bitforce::transposition_table::TranspositionTable;
use primitive_buffer::{Buffer, buf};

const ENGINE_NAME: &str = concat!(env!("CARGO_PKG_NAME"), " v", env!("CARGO_PKG_VERSION"));
const MAX_DEPTH: u8 = 64;

pub enum UciCommand<'a> {
    Uci,
    IsReady,
    UciNewGame,
    Position { fen: Option<&'a str>, moves: &'a str },
    Go(GoParams),
    Perft(Option<u8>),
    Quit,
}

#[derive(Default)]
pub struct GoParams {
    depth: Option<u8>,
    white_time: Option<u32>,
    black_time: Option<u32>,
    white_increment: Option<u32>,
    black_increment: Option<u32>,
    move_time: Option<u32>,
}

impl<'a> UciCommand<'a> {
    pub fn parse(cmd: &'a str) -> Option<Self> {
        let mut args = cmd.split_whitespace();

        let command: Option<Self> = match args.next()? {
            "uci" => Some(Self::Uci),
            "isready" => Some(Self::IsReady),
            "ucinewgame" => Some(Self::UciNewGame),
            "position" => {
                let rest: &str = cmd.strip_prefix("position")?.trim();

                let (head, moves) = match rest.split_once("moves") {
                    Some((h, t)) => (h.trim(), t.trim()),
                    None => (rest, ""),
                };

                let fen: Option<&str> = if head == "startpos" {
                    None
                } else {
                    Some(head.strip_prefix("fen")?.trim())
                };

                Some(Self::Position { fen, moves })
            }
            "go" => {
                let mut go_params: GoParams = GoParams::default();

                while let Some(token) = args.next() {
                    match token {
                        "depth" => go_params.depth = args.next().and_then(|d| d.parse().ok()),
                        "wtime" => go_params.white_time = args.next().and_then(|d| d.parse().ok()),
                        "btime" => go_params.black_time = args.next().and_then(|d| d.parse().ok()),
                        "winc" => go_params.white_increment = args.next().and_then(|d| d.parse().ok()),
                        "binc" => go_params.black_increment = args.next().and_then(|d| d.parse().ok()),
                        "movetime" => go_params.move_time = args.next().and_then(|d| d.parse().ok()),

                        "perft" => {
                            let depth: Option<u8> = args.next().and_then(|d| d.parse().ok());
                            return Some(Self::Perft(depth));
                        }
                        _ => {}
                    }
                }

                Some(Self::Go(go_params))
            }
            "quit" => Some(Self::Quit),
            _ => None,
        };

        command
    }
}

pub struct UciProtocol<W: Write> {
    board: ChessBoard,
    out: W,
    transposition_table: TranspositionTable,
}

impl<W: Write> UciProtocol<W> {
    pub fn new(out: W) -> Self {
        Self {
            board: ChessBoard::new(),
            out,
            transposition_table: TranspositionTable::new(512),
        }
    }

    fn send(out: &mut W, line: &str) {
        writeln!(out, "{line}").expect("failed to write");
        out.flush().expect("failed to flush")
    }

    pub fn run(&mut self) {
        let mut buf: String = String::new();

        loop {
            buf.clear();

            if io::stdin().read_line(&mut buf).expect("failed to read from stdin") == 0 {
                break;
            }

            let Some(cmd) = UciCommand::parse(&buf) else {
                continue;
            };

            if let UciCommand::Quit = cmd {
                break;
            };

            self.handle(cmd);
        }
    }

    pub fn handle(&mut self, cmd: UciCommand) {
        match cmd {
            UciCommand::Uci => {
                Self::send(&mut self.out, &format!("id name {}", ENGINE_NAME));
                Self::send(&mut self.out, "id author stitzed");
                Self::send(&mut self.out, "uciok")
            }
            UciCommand::IsReady => Self::send(&mut self.out, "readyok"),
            UciCommand::UciNewGame => {
                self.board = ChessBoard::new();
                self.transposition_table = TranspositionTable::new(512);
            }
            UciCommand::Position { fen, moves } => {
                if let Some(b) = Self::build_board(fen, moves) {
                    self.board = b
                }
            }
            UciCommand::Go(params) => {
                let mut search: Search = Search::new(&mut self.transposition_table);

                let (time, increment) = match self.board.current_turn() {
                    Color::White => (params.white_time, params.white_increment),
                    Color::Black => (params.black_time, params.black_increment),
                };

                let time_budget: u32 = match (params.move_time, time, increment) {
                    (Some(move_time), _, _) => move_time.saturating_sub(30),
                    (None, Some(time), increment) => time / 20 + increment.unwrap_or(0) / 2,
                    (None, None, _) => u32::MAX,
                };

                let best_move: Option<Move> = search.find_best_move(
                    &mut self.board,
                    params.depth.unwrap_or(MAX_DEPTH),
                    time_budget,
                    |search_info| {
                        Self::send(
                            &mut self.out,
                            &format!(
                                "info depth {} nodes {} score {}",
                                search_info.depth, search_info.nodes, search_info.best_score,
                            ),
                        )
                    },
                );

                match best_move {
                    Some(mv) => Self::send(&mut self.out, &format!("bestmove {mv}")),
                    None => Self::send(&mut self.out, "bestmove 0000"),
                }
            }
            UciCommand::Perft(depth) => {
                let start: Instant = Instant::now();
                let d: u8 = depth.unwrap_or(MAX_DEPTH);
                let total_nodes: u64 = perft_divide(&mut self.board, d, |mv, n| {
                    Self::send(&mut self.out, &format!("{mv}: {n}"))
                });
                let elapsed: Duration = start.elapsed();

                Self::send(&mut self.out, "");
                Self::send(&mut self.out, &format!("Nodes searched: {total_nodes}"));

                let ms: u64 = elapsed.as_millis() as u64;
                let nps: u64 = (total_nodes as f64 / elapsed.as_secs_f64()) as u64;

                Self::send(&mut self.out, &format!("info string time {ms} nps {nps}"))
            }
            UciCommand::Quit => {}
        }
    }

    fn build_board(fen: Option<&str>, moves_string: &str) -> Option<ChessBoard> {
        let mut board: ChessBoard = match fen {
            Some(fen) => ChessBoard::from_fen(fen).ok()?,
            None => ChessBoard::new(),
        };

        let mut moves: Buffer<Move, 256> = buf![];

        for mv in moves_string.split_whitespace() {
            moves.clear();

            let from_square: Square = mv.get(0..=1).and_then(|sq| Square::from_str(sq).ok())?;
            let to_square: Square = mv.get(2..=3).and_then(|sq| Square::from_str(sq).ok())?;

            let promotion_type: Option<Kind> = match mv.chars().nth(4) {
                Some('n') => Some(Kind::Knight),
                Some('b') => Some(Kind::Bishop),
                Some('r') => Some(Kind::Rook),
                Some('q') => Some(Kind::Queen),
                Some(_) => None,
                None => None,
            };

            board.generate_legal_moves(board.current_turn(), &mut moves);

            let legal_move: Option<&Move> = moves.iter().find(|&m| {
                m.from_square() == from_square && m.to_square() == to_square && m.promotion_type() == promotion_type
            });

            match legal_move {
                Some(&mv) => board.make_move(mv),
                None => return None,
            }
        }

        Some(board)
    }
}
