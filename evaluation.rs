/// Evaluation module combining Reckless NNUE with Stockfish + Lc0 Neural Networks
/// BLUNDERFISH 0.0.2 BETA: Hybrid traditional + NN evaluation

use crate::{board::Board, types::*, neural::NeuralNetwork};

/// Hybrid Evaluator combining traditional and neural network evaluation
pub struct Evaluator {
    /// Material values (Stockfish style)
    pub material_weights: [i32; 6],
    /// Neural network (Lc0 style) - optional
    pub neural_net: Option<NeuralNetwork>,
    /// Blend factor: 0.0 = pure traditional, 1.0 = pure neural
    pub nn_blend: f32,
}

impl Evaluator {
    pub fn new() -> Self {
        Evaluator {
            material_weights: [100, 320, 330, 500, 900, 10000], // P N B R Q K
            neural_net: None,
            nn_blend: 0.5, // Default: 50/50 blend
        }
    }

    /// Load and initialize neural network
    pub fn load_neural_network(&mut self, path: &str) -> Result<(), String> {
        let mut nn = NeuralNetwork::new();
        nn.load_from_onnx(path)?;
        self.neural_net = Some(nn);
        self.nn_blend = 1.0; // Use full NN when loaded
        Ok(())
    }

    /// Set neural network blend factor
    pub fn set_nn_blend(&mut self, blend: f32) {
        self.nn_blend = blend.clamp(0.0, 1.0);
    }

    /// Main hybrid evaluation function
    pub fn evaluate(&mut self, board: &Board) -> Score {
        let traditional_score = self.traditional_evaluate(board);
        
        // If neural network available, blend the scores
        let final_score = if let Some(nn) = &mut self.neural_net {
            let nn_output = nn.evaluate_position(board);
            // Convert NN value (-1 to 1) to centipawns
            let nn_score = (nn_output.value * 300.0) as i32; // Scale NN to cp
            
            // Blend traditional and neural evaluations
            let blended = (traditional_score.0 as f32 * (1.0 - self.nn_blend)
                + nn_score as f32 * self.nn_blend) as i32;
            
            Score(blended)
        } else {
            traditional_score
        };

        final_score
    }

    /// Traditional evaluation (Stockfish + Reckless style)
    pub fn traditional_evaluate(&self, board: &Board) -> Score {
        let mut eval = Score::DRAW;

        // Material evaluation
        for color in [Color::White, Color::Black] {
            let sign = if color == Color::White { 1 } else { -1 };
            for piece_type in 0..6 {
                let bb = board.pieces[color.index()][piece_type];
                let piece_value = self.material_weights[piece_type];
                eval.0 += sign * piece_value * bb.popcount() as i32;
            }
        }

        // Halfmove clock decay (endgame approaching)
        let halfmove_factor = (200 - board.state.halfmove_clock as i32).max(1);
        eval.0 = eval.0 * halfmove_factor / 200;

        // Center pawn bonus (from Lc0's positional terms)
        eval.0 += self.positional_bonus(board);

        eval
    }

    /// Positional bonuses (Lc0-inspired)
    fn positional_bonus(&self, board: &Board) -> i32 {
        let mut bonus = 0;

        // King safety
        let white_king = board.king_square(Color::White);
        let black_king = board.king_square(Color::Black);

        // Centralization bonus for attacking pieces
        for color in [Color::White, Color::Black] {
            let sign = if color == Color::White { 1 } else { -1 };
            
            // Knights centralized
            for sq in 0..64 {
                if board.pieces[color.index()][1].has(crate::types::Square(sq as u8)) {
                    let center_dist = ((sq % 8) as i32 - 3).abs() + ((sq / 8) as i32 - 3).abs();
                    bonus += sign * (7 - center_dist) * 3;
                }
            }
            
            // Bishops on long diagonals
            for sq in 0..64 {
                if board.pieces[color.index()][2].has(crate::types::Square(sq as u8)) {
                    let diag_len = std::cmp::min(sq % 8, sq / 8)
                        + std::cmp::min(7 - sq % 8, 7 - sq / 8);
                    bonus += sign * (diag_len as i32 - 4) * 2;
                }
            }
        }

        bonus
    }

    pub fn simple_eval(&mut self, board: &Board) -> i32 {
        self.evaluate(board).0
    }

    /// Get neural network if available
    pub fn get_neural_net(&self) -> Option<&NeuralNetwork> {
        self.neural_net.as_ref()
    }

    /// Clear NN cache
    pub fn clear_cache(&mut self) {
        if let Some(nn) = &mut self.neural_net {
            nn.clear_cache();
        }
    }
}

impl Default for Evaluator {
    fn default() -> Self {
        Self::new()
    }
}
