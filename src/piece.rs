pub struct Piece {
    pub pattern: Vec<Vec<char>>,
}

impl Piece {
    pub fn new(_width: usize, _height: usize, pattern: Vec<Vec<char>>) -> Self {
        Self { pattern }
    }

    pub fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.pattern.iter().enumerate().flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &c)| {
                if c != '.' { Some((x, y)) } else { None }
            })
        })
    }
}
