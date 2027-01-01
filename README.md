# bitforce - a UCI chess engine written in Rust from scratch.

## Features

- **Bitboard board representation** — one bitboard per piece type and color, plus per-color occupancy
- **FEN** parsing and serialization
- **Fully legal move generation** — pins, checks, en passant, castling and promotions are handled during
  generation using pinned rays and check masks
- **Sliding piece attacks** via [Hyperbola Quintessence](https://chessprogramming.org/Hyperbola_Quintessence) and a [precomputed first-rank
  lookup table](https://chessprogramming.org/First_Rank_Attacks)
- **Compact 32-bit move encoding**
- **Make / unmake move** with castling rights and en passant tracking
- **Perft** with bulk counting at the leaf level
- **Search** — negamax with [alpha-beta pruning](https://chessprogramming.org/Alpha-Beta),
  [iterative deepening](https://chessprogramming.org/Iterative_Deepening), time management and mate-distance scoring
- **Transposition table** (512 MB) with [Zobrist hashing](https://chessprogramming.org/Zobrist_Hashing), the stored
  best move is searched first
- **Draw detection** — repetitions and the 50-move rule
- **Evaluation** — [tapered](https://chessprogramming.org/Tapered_Eval) material and piece-square tables with
  [PeSTO](https://chessprogramming.org/PeSTO%27s_Evaluation_Function) values
- **UCI protocol**
- Stack-allocated move buffers via [`primitive-buffer`](https://crates.io/crates/primitive-buffer), move
  generation does not allocate on the heap

## Usage

BitForce speaks UCI over stdin/stdout, so you can plug it into any UCI-compatible GUI.

```text
uci
id name bitforce v0.2.0
id author stitzed
uciok
isready
readyok
position startpos moves e2e4 e7e5
go depth 5
info depth 1 nodes <n> score cp <x>
...
bestmove <move>
quit
```

### Supported UCI commands

| Command                                          | Notes                                                      |
| ------------------------------------------------ | -----------------------------------------------------------|
| `uci`                                            | Replies with engine name, author and `uciok`               |
| `isready`                                        | Replies with `readyok`                                     |
| `ucinewgame`                                     | Resets the board and clears the transposition table        |
| `position startpos [moves ...]`                  | Sets start position with moves in LAN (`e2e4`, `e7e8q`)    |
| `position fen <FEN> [moves ...]`                 | Sets position from FEN with moves in LAN (`e2e4`, `e7e8q`) |
| `go [depth N]`                                   | Searches to depth `N`, defaults to `64`                    |
| `go movetime <ms>`                               | Time limit per move, minus a 30 ms safety margin           |
| `go wtime <ms> btime <ms> [winc <ms> binc <ms>]` | Uses 1/20 of the remaining time plus half the increment    |
| `go perft N`                                     | Perft with per-move node counts (non-standard)             |
| `quit`                                           | Exits                                                      |

During the search the engine prints `info depth ... nodes ... score cp/mate ...` after each completed depth.

### Current limitations

- No `stop` or `setoption`, and `go infinite` cannot be interrupted
- `info` output has no `pv`, `time` or `nps`
- No quiescence search, move ordering is limited to the best move found earlier

## Testing and benchmarks

```sh
cargo test     # perft checks (start position up to depth 6, Kiwipete up to depth 5)
cargo bench    # perft speed benchmark (criterion)
```

Tests are compiled with the `release` profile, since perft is far too slow in debug mode.