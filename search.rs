/// Alpha-Beta Search combining Reckless + Stockfish + Lc0 approaches
/// BLUNDERFISH 0.0.2: Neural network-guided search

use crate::{board::Board, evaluation::Evaluator, types::*};
use std::collections::HashMap;

/// Search parameters with NN options
#[derive(Clone, Copy)]
pub struct SearchParams {
    pub depth: usize,
    pub time_limit_ms: u64,
    pub nodes_limit: u64,
    pub use_neural_guidance: bool,  // NEW: Use NN for move ordering
}

impl Default for SearchParams {
    fn default() -> Self {
        SearchParams {
            depth: 20,
            time_limit_ms: 1000,
            nodes_limit: u64::MAX,
            use_neural_guidance: true,  // Default: use neural network if available
        }
    }
}

/// Search result
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub best_move: Option<Move>,
    pub score: Score,
    pub depth: usize,
    pub nodes: u64,
}

pub struct Searcher {
    evaluator: Evaluator,
    transposition_table: HashMap<u64, TranspositionEntry>,
    nodes_searched: u64,
}

#[derive(Clone, Copy)]
struct TranspositionEntry {
    score: Score,
    depth: usize,
    bound: Bound,
}

impl Searcher {
    pub fn new() -> Self {
        Searcher {
            evaluator: Evaluator::new(),
            transposition_table: HashMap::new(),
            nodes_searched: 0,
        }
    }

    /// Main search entry point - iterative deepening with alpha-beta
    pub fn search(&mut self, board: &Board, params: SearchParams) -> SearchResult {
        self.nodes_searched = 0;
        let mut best_move = None;
        let mut best_score = Score::MIN_EVAL;

        // Iterative deepening
        for depth in 1..=params.depth {
            let alpha = Score::MIN_EVAL;
            let beta = Score::MAX_EVAL;

            let (move_score, mv) = self.alpha_beta(board, depth, alpha, beta);

            if let Some(m) = mv {
                best_move = Some(m);
                best_score = move_score;
            }

            if self.nodes_searched > params.nodes_limit {
                break;
            }
        }

        SearchResult {
            best_move,
            score: best_score,
            depth: params.depth,
            nodes: self.nodes_searched,
        }
    }

    /// Alpha-Beta pruning - core search algorithm
    fn alpha_beta(
        &mut self,
        board: &Board,
        depth: usize,
        mut alpha: Score,
        beta: Score,
    ) -> (Score, Option<Move>) {
        self.nodes_searched += 1;

        // Terminal nodes
        if depth == 0 {
            let score = self.evaluator.evaluate(board);
            return (score, None);
        }

        let moves = board.generate_legal_moves();
        if moves.is_empty() {
            return if board.is_in_check() {
                (Score::mated_in(depth as u32), None)
            } else {
                (Score::DRAW, None)
            };
        }

        let mut best_score = Score::MIN_EVAL;
        let mut best_move = None;

        // Sort moves using neural network policy if available (Lc0 style)
        let mut moves = moves;
        if let Some(nn) = self.evaluator.get_neural_net() {
            if let Some(policy_move) = nn.get_policy_move(board) {
                // Prioritize policy move
                if let Some(pos) = moves.iter().position(|&m| m == policy_move) {
                    moves.swap(0, pos);
                }
            }
        }

        for mv in moves {
            let mut board_copy = board.clone();
            if board_copy.make_move(mv) {
                let (score, _) = self.alpha_beta(&mut board_copy, depth - 1, -beta, -alpha);
                let score = Score(-score.0);

                if score > best_score {
                    best_score = score;
                    best_move = Some(mv);

                    alpha = alpha.max(score);
                    if alpha >= beta {
                        break;
                    }
                }
            }
        }

        (best_score, best_move)
    }

    /// Get neural network reference (for policy-based move ordering)
    pub fn get_evaluator_mut(&mut self) -> &mut Evaluator {
        &mut self.evaluator
    }

    pub fn clear_tt(&mut self) {
        self.transposition_table.clear();
        self.nodes_searched = 0;
    }
}

impl Default for Searcher {
    fn default() -> Self {
        Self::new()
    }
}
