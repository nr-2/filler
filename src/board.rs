use std::collections::VecDeque;

use crate::piece::Piece;
use crate::player::Player;

pub struct Board {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<char>>,
}

impl Board {
    pub fn new(width: usize, height: usize, grid: Vec<Vec<char>>) -> Self {
        Self { width, height, grid }
    }

    pub fn cell(&self, x: usize, y: usize) -> char {
        self.grid[y][x]
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    pub fn bfs_distances(&self, sources: &[(usize, usize)]) -> Vec<Vec<i32>> {
        let mut dist = vec![vec![i32::MAX; self.width]; self.height];
        let mut queue = VecDeque::new();

        for &(x, y) in sources {
            if dist[y][x] == i32::MAX {
                dist[y][x] = 0;
                queue.push_back((x, y));
            }
        }

        while let Some((x, y)) = queue.pop_front() {
            let d = dist[y][x];
            for (nx, ny) in self.neighbors(x, y) {
                if dist[ny][nx] == i32::MAX {
                    dist[ny][nx] = d + 1;
                    queue.push_back((nx, ny));
                }
            }
        }

        dist
    }

    fn neighbors(&self, x: usize, y: usize) -> Vec<(usize, usize)> {
        let mut n = Vec::with_capacity(4);
        if x > 0 { n.push((x - 1, y)); }
        if x + 1 < self.width { n.push((x + 1, y)); }
        if y > 0 { n.push((x, y - 1)); }
        if y + 1 < self.height { n.push((x, y + 1)); }
        n
    }

    pub fn find_valid_placements(
        &self,
        piece: &Piece,
        me: &Player,
        opponent: &Player,
    ) -> Vec<(usize, usize)> {
        let mut moves = Vec::new();

        'outer: for y in 0..self.height {
            for x in 0..self.width {
                let mut overlaps = 0;

                for (px, py) in piece.cells() {
                    let bx = x + px;
                    let by = y + py;

                    if bx >= self.width || by >= self.height {
                        continue 'outer;
                    }

                    let c = self.grid[by][bx];

                    if opponent.owns(c) {
                        continue 'outer;
                    }

                    if me.owns(c) {
                        overlaps += 1;
                        if overlaps > 1 {
                            continue 'outer;
                        }
                    }
                }

                if overlaps == 1 {
                    moves.push((x, y));
                }
            }
        }

        moves
    }
}