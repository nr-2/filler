use crate::types::{Board, Piece, Player};

pub fn find_move(board: &Board, piece: &Piece, me: &Player, opponent: &Player) -> (usize, usize) {
    for row in 0..board.height {
        for col in 0..board.width {
            if is_valid(board, piece, col, row, me, opponent) {
                eprintln!("Best move: {} {}", col, row);
                return (col, row);
            }
        }
    }
    eprintln!("No valid move found!");
    (0, 0)
}

fn is_valid(board: &Board, piece: &Piece, col: usize, row: usize, me: &Player, opponent: &Player) -> bool {
    let mut overlap = 0;

    for pr in 0..piece.height {
        for pc in 0..piece.width {
            if piece.pattern[pr][pc] == '.' {
                continue;
            }

            let bc = col + pc;
            let br = row + pr;

            if bc >= board.width || br >= board.height {
                return false;
            }

            let cell = board.grid[br][bc];

            if opponent.owns(cell) {
                return false;
            }

            if me.owns(cell) {
                overlap += 1;
                if overlap > 1 {
                    return false;
                }
            }
        }
    }

    overlap == 1
}