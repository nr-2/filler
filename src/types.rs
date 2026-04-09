pub struct Board {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<char>>,
}

pub struct Piece {
    pub width: usize,
    pub height: usize,
    pub pattern: Vec<Vec<char>>,
}


pub struct Player {
    pub number: u8,
    pub territory: char,    // '@' or '$'
    pub last_placed: char,  // 'a' or 's'
}

impl Player {
    pub fn new(number: u8) -> Self {
        match number {
            1 => Self { number: 1, territory: '@', last_placed: 'a' },
            _ => Self { number: 2, territory: '$', last_placed: 's' },
        }
    }

    pub fn owns(&self, c: char) -> bool {
        c == self.territory || c == self.last_placed
    }
}