mod types;
mod ai;
use types::{Board, Piece, Player};
use ai::find_move;
use std::io::{self, BufRead};

fn parse_board_header(line: &str) -> (usize, usize) {
    let line = line.trim_end_matches(':');
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width: usize = parts[1].parse().unwrap();
    let height: usize = parts[2].parse().unwrap();
    (width, height)
}

fn parse_piece_header(line: &str) -> (usize, usize) {
    let line = line.trim_end_matches(':');
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width: usize = parts[1].parse().unwrap();
    let height: usize = parts[2].parse().unwrap();
    (width, height)
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let first_line = lines.next().unwrap().unwrap();
    let player_number = if first_line.contains("p1") { 1u8 } else { 2u8 };
    eprintln!("I am player {}", player_number);

    let me = Player::new(player_number);
    let opponent = Player::new(if player_number == 1 { 2 } else { 1 });
    eprintln!("My symbol: {}, opponent: {}", me.territory, opponent.territory);

    loop {
        let board_line = match lines.next() {
            Some(Ok(line)) => line,
            _ => break,
        };
        let (width, height) = parse_board_header(&board_line);

        lines.next(); // skip column numbers

        let mut grid: Vec<Vec<char>> = Vec::new();
        for _ in 0..height {
            let line = lines.next().unwrap().unwrap();
            let row: Vec<char> = line.split_whitespace().nth(1).unwrap().chars().collect();
            grid.push(row);
        }
        let board = Board { width, height, grid };

        let piece_line = lines.next().unwrap().unwrap();
        let (piece_width, piece_height) = parse_piece_header(&piece_line);

        let mut pattern: Vec<Vec<char>> = Vec::new();
        for _ in 0..piece_height {
            let line = lines.next().unwrap().unwrap();
            let row: Vec<char> = line.chars().collect();
            pattern.push(row);
        }
        let piece = Piece { width: piece_width, height: piece_height, pattern };

        eprintln!("Turn: Board {}x{}, Piece {}x{}", board.width, board.height, piece.width, piece.height);

        let (col, row) = find_move(&board, &piece, &me, &opponent);
        println!("{} {}", col, row);
    }
}