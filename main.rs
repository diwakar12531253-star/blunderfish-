/// BLUNDERFISH - UCI Chess Engine
/// A hybrid engine combining Reckless and Stockfish
///
/// Usage: blunderfish [uci options]

use std::collections::VecDeque;

fn main() {
    blunderfish::initialize();

    let buffer: VecDeque<String> = std::env::args().skip(1).collect();
    blunderfish::uci::message_loop(buffer);
}
