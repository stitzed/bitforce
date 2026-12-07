const fn splitmix64_next(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z: u64 = *seed;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub struct ZobristHash {
    pub pieces: [[u64; 64]; 12],
    pub en_passant: [u64; 64],
    pub castling: [u64; 16],
    pub side: u64,
}

const SEED: u64 = 42;

pub const ZOBRIST_TABLE: ZobristHash = {
    let mut seed: u64 = SEED;
    let mut zobrist = ZobristHash {
        pieces: [[0; 64]; 12],
        en_passant: [0; 64],
        castling: [0; 16],
        side: splitmix64_next(&mut seed),
    };

    let mut i: usize = 0;
    while i < 12 {
        let mut j: usize = 0;
        while j < 64 {
            zobrist.pieces[i][j] = splitmix64_next(&mut seed);
            j += 1
        }
        i += 1
    }

    i = 0;
    while i < 64 {
        zobrist.en_passant[i] = splitmix64_next(&mut seed);
        i += 1
    }

    i = 0;
    while i < 16 {
        zobrist.castling[i] = splitmix64_next(&mut seed);
        i += 1
    }

    zobrist
};
