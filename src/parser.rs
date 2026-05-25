pub fn parse_player_number(line: &str) -> u8 {
    if line.contains("p1") { 1 } else { 2 }
}

pub fn parse_board_header(line: &str) -> Option<(usize, usize)> {
    parse_dimensions(line, "Anfield ")
}

pub fn parse_piece_header(line: &str) -> Option<(usize, usize)> {
    parse_dimensions(line, "Piece ")
}

fn parse_dimensions(line: &str, prefix: &str) -> Option<(usize, usize)> {
    let rest = line.strip_prefix(prefix)?;
    let colon = rest.find(':')?;
    let mut parts = rest[..colon].split_whitespace();
    let w = parts.next()?.parse().ok()?;
    let h = parts.next()?.parse().ok()?;
    Some((w, h))
}

pub fn parse_board_row(line: &str) -> Vec<char> {
    match line.find(' ') {
        Some(pos) => line[pos + 1..].chars().collect(),
        None => line.chars().collect(),
    }
}