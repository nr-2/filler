use std::io::{self, BufRead};



fn parse_piece_header(line: &str) -> (usize, usize) {
    // line looks like: "Piece 4 1:"
    let line = line.trim_end_matches(':');
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width: usize = parts[1].parse().unwrap();
    let height: usize = parts[2].parse().unwrap();
    (width, height)
}


fn parse_board_header(line: &str) -> (usize, usize) {
    // line looks like: "Anfield 20 15:"
    let line = line.trim_end_matches(':');
    let parts: Vec<&str> = line.split_whitespace().collect();
    let width: usize = parts[1].parse().unwrap();
    let height: usize = parts[2].parse().unwrap();
    (width, height)
}

fn main() {
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    // First line tells us which player we are
    // Example: "$$$ exec p1 : [robots/bender]"
    let first_line = lines.next().unwrap().unwrap();
    let player_number = if first_line.contains("p1") { 1u8 } else { 2u8 };

    eprintln!("I am player {}", player_number); // debug only

    let board_line = lines.next().unwrap().unwrap();
    let (width, height) = parse_board_header(&board_line);

    eprintln!("Board is {} wide and {} tall", width, height);


    // Skip the column numbers line
lines.next();

// Read the board rows
let mut board: Vec<Vec<char>> = Vec::new();
for _ in 0..height {
    let line = lines.next().unwrap().unwrap();
    // Each row looks like "000 .......@......"
    // We only want the part after the space
    let row: Vec<char> = line.split_whitespace().nth(1).unwrap().chars().collect();
    board.push(row);
}

eprintln!("Board has {} rows", board.len());
eprintln!("First row: {:?}", board[0]);


// Read piece header
let piece_line = lines.next().unwrap().unwrap();
let (piece_width, piece_height) = parse_piece_header(&piece_line);

// Read piece rows
let mut piece: Vec<Vec<char>> = Vec::new();
for _ in 0..piece_height {
    let line = lines.next().unwrap().unwrap();
    let row: Vec<char> = line.chars().collect();
    piece.push(row);
}

eprintln!("Piece {}x{}: {:?}", piece_width, piece_height, piece);


    
}