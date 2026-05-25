#[allow(dead_code)]
pub struct Piece {
    pub width: usize,
    pub height: usize,
    pub pattern: Vec<Vec<char>>,
}

impl Piece {
    pub fn new(width: usize, height: usize, pattern: Vec<Vec<char>>) -> Self {
        Self { width, height, pattern }
    }

    pub fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.pattern.iter().enumerate().flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &c)| {
                if c != '.' { Some((x, y)) } else { None }
            })
        })
    }
}