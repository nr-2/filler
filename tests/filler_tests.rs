use filler::board::Board;
use filler::parser::{parse_board_header, parse_board_row, parse_piece_header, parse_player_number};
use filler::piece::Piece;
use filler::player::Player;


fn make_board(rows: Vec<&str>) -> Board {
    let height = rows.len();
    let width = rows.first().map(|r| r.len()).unwrap_or(0);
    let grid = rows.iter().map(|r| r.chars().collect()).collect();
    Board::new(width, height, grid)
}

fn make_piece(rows: Vec<&str>) -> Piece {
    let height = rows.len();
    let width = rows.first().map(|r| r.len()).unwrap_or(0);
    let pattern = rows.iter().map(|r| r.chars().collect()).collect();
    Piece::new(width, height, pattern)
}

// --- input Parsing ---

#[test]
fn test_parse_player_number_p1() {
    assert_eq!(parse_player_number("$$$ exec p1 : [robots/bender]"), 1);
}

#[test]
fn test_parse_player_number_p2() {
    assert_eq!(parse_player_number("$$$ exec p2 : [robots/terminator]"), 2);
}

#[test]
fn test_parse_board_header_valid() {
    assert_eq!(parse_board_header("Anfield 20 15:"), Some((20, 15)));
}

#[test]
fn test_parse_board_header_invalid() {
    assert_eq!(parse_board_header("garbage line"), None);
}

#[test]
fn test_parse_piece_header_valid() {
    assert_eq!(parse_piece_header("Piece 4 1:"), Some((4, 1)));
}

#[test]
fn test_parse_piece_header_invalid() {
    assert_eq!(parse_piece_header("not a piece"), None);
}

#[test]
fn test_parse_board_row_strips_row_number() {
    let row = parse_board_row("002 .........@..........");
    assert_eq!(row[9], '@');
    assert_eq!(row[0], '.');
}

#[test]
fn test_parse_board_row_no_prefix() {
    let row = parse_board_row("..@..");
    assert_eq!(row, vec!['.', '.', '@', '.', '.']);
}

// --- Valid Placement Logic ---

#[test]
fn test_exactly_one_overlap_is_valid() {
    // '@' at (2,1) — placing 1x1 piece directly on it = 1 overlap = valid
    let board = make_board(vec![
        ".....",
        "..@..",
        ".....",
    ]);
    let piece = make_piece(vec!["#"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(moves.contains(&(2, 1)), "should allow placement on own territory");
}

#[test]
fn test_zero_overlap_is_rejected() {
    // '@' at (0,0) — placing 1x1 piece far away = 0 overlap = invalid
    let board = make_board(vec![
        "@....",
        ".....",
    ]);
    let piece = make_piece(vec!["#"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(!moves.contains(&(4, 1)), "zero overlap should be rejected");
}

#[test]
fn test_two_overlaps_is_rejected() {
    // '@@' at (0,0)-(1,0) — placing "##" at x=0 hits both = 2 overlaps = invalid
    let board = make_board(vec![
        "@@...",
        ".....",
    ]);
    let piece = make_piece(vec!["##"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(!moves.contains(&(0, 0)), "two overlaps should be rejected");
}

#[test]
fn test_opponent_overlap_is_rejected() {
    // '@' at (0,0), '$' at (1,0) — placing "##" at x=0 hits opponent = invalid
    let board = make_board(vec![
        "@$...",
        ".....",
    ]);
    let piece = make_piece(vec!["##"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(!moves.contains(&(0, 0)), "opponent overlap should be rejected");
}

// --- Boundary Conditions ---

#[test]
fn test_piece_never_exceeds_right_edge() {
    let board = make_board(vec![
        "...@",
        "....",
    ]);
    let piece = make_piece(vec!["##"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    let piece_width = piece.pattern[0].len() as i32;
    for &(x, y) in &moves {
        assert!(
            x + piece_width <= board.width as i32,
            "piece at ({}, {}) exceeds right edge",
            x, y
        );
    }
}

#[test]
fn test_piece_never_exceeds_bottom_edge() {
    let board = make_board(vec![
        "....",
        "..@.",
    ]);
    let piece = make_piece(vec!["#", "#"]); // 1 wide, 2 tall
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    let piece_height = piece.pattern.len() as i32;
    for &(x, y) in &moves {
        assert!(
            y + piece_height <= board.height as i32,
            "piece at ({}, {}) exceeds bottom edge",
            x, y
        );
    }
}

#[test]
fn test_negative_origin_with_empty_piece_margin_is_valid() {
    let board = make_board(vec![
        "@...",
        "....",
    ]);
    let piece = make_piece(vec![".#"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(moves.contains(&(-1, 0)), "leading empty cells may sit outside the board");
}

#[test]
fn test_no_valid_moves_when_blocked() {
    // Completely surrounded by opponent
    let board = make_board(vec![
        "$$$",
        "$@$",
        "$$$",
    ]);
    let piece = make_piece(vec!["##"]);
    let me = Player::new(1);
    let opponent = Player::new(2);

    let moves = board.find_valid_placements(&piece, &me, &opponent);
    assert!(moves.is_empty(), "should have no valid moves when fully blocked");
}


#[test]
fn test_output_format_normal_move() {
    let (x, y): (usize, usize) = (7, 2);
    let output = format!("{} {}", x, y);
    assert_eq!(output, "7 2");
    let parts: Vec<&str> = output.split_whitespace().collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0].parse::<usize>().unwrap(), x);
    assert_eq!(parts[1].parse::<usize>().unwrap(), y);
}

#[test]
fn test_output_format_no_move() {
    let output = format!("{} {}", 0, 0);
    assert_eq!(output, "0 0");
}
