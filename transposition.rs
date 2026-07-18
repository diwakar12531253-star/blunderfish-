/// Transposition table

use std::collections::HashMap;
use crate::types::{Score, Bound};

pub struct TranspositionTable {
    entries: HashMap<u64, TTEntry>,
}

pub struct TTEntry {
    pub score: Score,
    pub depth: usize,
    pub bound: Bound,
}

impl TranspositionTable {
    pub fn new() -> Self {
        TranspositionTable {
            entries: HashMap::new(),
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

impl Default for TranspositionTable {
    fn default() -> Self {
        Self::new()
    }
}
