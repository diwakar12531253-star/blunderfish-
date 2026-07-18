#![allow(clippy::manual_is_multiple_of)]
#![allow(clippy::if_same_then_else)]
#![allow(unsafe_op_in_unsafe_fn)]
#![doc = include_str!("../README.md")]

/// BLUNDERFISH 0.0.2 BETA - Hybrid Chess Engine
/// Combines Reckless (Rust) + Stockfish (C++) + Lc0 (Neural Networks)
/// 
/// Core Modules:
/// - board: Board representation & move generation
/// - evaluation: Neural network + traditional evaluation
/// - search: Alpha-beta with NN policy guidance
/// - neural: Neural network backend (Lc0-style)
/// - transposition: Transposition table
/// - thread: Multi-threaded search

pub mod board;
pub mod evaluation;
pub mod history;
pub mod lookup;
pub mod misc;
pub mod movepick;
pub mod nnue;
pub mod neural;          // NEW: Lc0-style neural network
pub mod neural_backend;  // NEW: NN backend implementations
pub mod batch;           // NEW: Batch processing for NN
pub mod numa;
pub mod parameters;
pub mod search;
pub mod stack;
pub mod thread;
pub mod threadpool;
pub mod time;
pub mod transposition;
pub mod types;
pub mod uci;

#[cfg(feature = "syzygy")]
pub mod tb;

#[cfg(feature = "syzygy")]
#[allow(warnings)]
pub mod bindings;

pub use board::Board;
pub use evaluation::Evaluator;
pub use neural::NeuralNetwork;  // NEW: Neural network inference
pub use search::Searcher;
pub use uci::Engine;

/// Initialize engine subsystems
pub fn initialize() {
    lookup::initialize();
    nnue::initialize();
    neural::initialize();  // Initialize neural network backend
}
