
#[allow(dead_code)]

pub struct Player {
    pub number: u8,
    pub territory: char,
    pub last_placed: char,
}

impl Player {
    pub fn new(number: u8) -> Self {
        let (territory, last_placed) = if number == 1 { ('@', 'a') } else { ('$', 's') };
        Self { number, territory, last_placed }
    }

    pub fn owns(&self, c: char) -> bool {
        c == self.territory || c == self.last_placed
    }
}