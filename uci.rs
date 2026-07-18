/// UCI Protocol Implementation

use crate::{board::Board, search::{Searcher, SearchParams}, types::*};
use std::collections::VecDeque;
use std::io::{self, BufRead};

pub struct Engine {
    pub name: &'static str,
    pub version: &'static str,
    pub author: &'static str,
    pub variant: &'static str,
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            name: "BLUNDERFISH",
            version: "0.0.2",
            author: "Hybrid: Reckless + Stockfish + Lc0",
            variant: "BETA (Neural Network Edition)",
        }
    }
}

pub fn message_loop(_buffer: VecDeque<String>) {
    let stdin = io::stdin();
    let mut reader = stdin.lock();
    let mut input = String::new();
    let mut board = Board::new();
    let mut searcher = Searcher::new();
    let engine = Engine::new();

    loop {
        input.clear();
        if reader.read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();
        let parts: Vec<&str> = input.split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "uci" => {
                println!("id name {} {}", engine.name, engine.variant);
                println!("id version {}", engine.version);
                println!("id author {}", engine.author);
                println!("option name Depth type spin default 20 min 1 max 128");
                println!("option name NeuralNetwork type string default weights.onnx");
                println!("option name UsesNN type check default true");
                println!("uciok");
            }
            "isready" => {
                println!("readyok");
            }
            "position" => {
                handle_position(&mut board, &parts);
            }
            "go" => {
                let params = parse_go_options(&parts);
                let result = searcher.search(&board, params);

                if let Some(best_move) = result.best_move {
                    println!("bestmove {}", best_move.to_uci());
                }
            }
            "quit" => break,
            "d" => {
                println!("{}", board);
            }
            _ => {}
        }
    }
}

fn handle_position(board: &mut Board, parts: &[&str]) {
    if parts.len() < 2 {
        return;
    }

    match parts[1] {
        "startpos" => {
            *board = Board::new();
            if parts.len() > 2 && parts[2] == "moves" {
                for mv_str in &parts[3..] {
                    if let Some(mv) = Move::from_uci(mv_str) {
                        let _ = board.make_move(mv);
                    }
                }
            }
        }
        "fen" => {
            let fen_end = parts
                .iter()
                .position(|&x| x == "moves")
                .unwrap_or(parts.len());

            if fen_end >= 7 {
                let fen = parts[2..fen_end].join(" ");
                if let Ok(new_board) = Board::from_fen(&fen) {
                    *board = new_board;
                    
                    if fen_end < parts.len() && parts[fen_end] == "moves" {
                        for mv_str in &parts[fen_end + 1..] {
                            if let Some(mv) = Move::from_uci(mv_str) {
                                let _ = board.make_move(mv);
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn parse_go_options(parts: &[&str]) -> SearchParams {
    let mut params = SearchParams::default();

    let mut i = 1;
    while i < parts.len() {
        match parts[i] {
            "depth" => {
                if i + 1 < parts.len() {
                    params.depth = parts[i + 1].parse().unwrap_or(20);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "wtime" | "btime" => {
                if i + 1 < parts.len() {
                    params.time_limit_ms = parts[i + 1].parse().unwrap_or(1000);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            "nodes" => {
                if i + 1 < parts.len() {
                    params.nodes_limit = parts[i + 1].parse().unwrap_or(u64::MAX);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }

    params
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}
