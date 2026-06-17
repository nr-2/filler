mod ai;
mod board;
mod parser;
mod piece;
mod player;
#[cfg(feature = "visualizer")]
mod visualizer;

use std::io::{self, BufRead};

use ai::FillerAi;
use parser::{parse_board_header, parse_board_row, parse_piece_header, parse_player_number};
use piece::Piece;
#[cfg(feature = "visualizer")]
use visualizer::Visualizer;

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let player_number = match lines.next() {
        Some(Ok(line)) => parse_player_number(&line),
        _ => return,
    };

    let mut ai = FillerAi::new(player_number);

    #[cfg(feature = "visualizer")]
    let mut viz: Option<Visualizer> = None;

    loop {
        let (width, height) = match lines.next() {
            Some(Ok(line)) => match parse_board_header(&line) {
                Some(dims) => dims,
                None => break,
            },
            _ => break,
        };

        lines.next();

        let mut grid = Vec::with_capacity(height);
        for _ in 0..height {
            match lines.next() {
                Some(Ok(row)) => grid.push(parse_board_row(&row)),
                _ => break,
            }
        }

        ai.update_board(width, height, grid);

        #[cfg(feature = "visualizer")]
        {
            let v = viz.get_or_insert_with(|| Visualizer::new(width, height));
            v.render(&ai.board, &ai.me, &ai.opponent);
        }

        let (pw, ph) = match lines.next() {
            Some(Ok(line)) => match parse_piece_header(&line) {
                Some(dims) => dims,
                None => break,
            },
            _ => break,
        };

        let mut pattern = Vec::with_capacity(ph);
        for _ in 0..ph {
            match lines.next() {
                Some(Ok(row)) => pattern.push(row.chars().collect()),
                _ => break,
            }
        }

        ai.update_piece(Piece::new(pw, ph, pattern));

        match ai.find_best_move() {
            Some((x, y)) => println!("{} {}", x, y),
            None => println!("0 0"),
        }
    }

    #[cfg(feature = "visualizer")]
    if let Some(v) = viz.as_mut() {
        v.wait_until_closed();
    }
}
