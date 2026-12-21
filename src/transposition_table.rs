use std::mem::size_of;
use std::ops::{Index, IndexMut};

use crate::piece_move::Move;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Bound {
    Lower,
    Upper,
}

#[derive(Clone, Copy)]
pub struct TTEntry {
    pub hash: u64,
    pub depth: u8,
    pub bound: Option<Bound>,
    pub score: i32,
    pub best_move: Option<Move>,
}

impl TTEntry {
    const EMPTY: Self = Self {
        hash: 0,
        depth: 0,
        bound: None,
        score: 0,
        best_move: None,
    };

    pub fn new(hash: u64, depth: u8, bound: Option<Bound>, score: i32, best_move: Option<Move>) -> Self {
        Self {
            hash,
            depth,
            bound,
            score,
            best_move,
        }
    }
}

pub struct TranspositionTable(Box<[TTEntry]>);

impl TranspositionTable {
    pub fn new(size_mb: usize) -> Self {
        let bytes: usize = size_mb * 1024 * 1024;
        let entries: usize = bytes.checked_div(size_of::<TTEntry>()).unwrap_or(1);

        Self(vec![TTEntry::EMPTY; entries].into_boxed_slice())
    }

    pub fn probe(&self, hash: u64) -> Option<TTEntry> {
        let entry: TTEntry = self[hash];

        if entry.hash == hash { Some(entry) } else { None }
    }

    fn index(&self, hash: u64) -> usize {
        ((hash as u128 * self.0.len() as u128) >> 64) as usize
    }
}

impl Index<u64> for TranspositionTable {
    type Output = TTEntry;

    fn index(&self, index: u64) -> &Self::Output {
        &self.0[self.index(index)]
    }
}

impl IndexMut<u64> for TranspositionTable {
    fn index_mut(&mut self, index: u64) -> &mut Self::Output {
        &mut self.0[self.index(index)]
    }
}
