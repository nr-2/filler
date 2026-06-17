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

    #[allow(dead_code)]
    pub fn cell(&self, x: usize, y: usize) -> char {
        self.grid[y][x]
    }

    #[allow(dead_code)]
    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    pub fn bfs_distances_blocked(
        &self,
        sources: &[(usize, usize)],
        blocked: &[char],
    ) -> Vec<Vec<i32>> {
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
                if dist[ny][nx] == i32::MAX && !blocked.contains(&self.grid[ny][nx]) {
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
    ) -> Vec<(i32, i32)> {
        let mut moves = Vec::new();

        let cells: Vec<(usize, usize)> = piece.cells().collect();
        if cells.is_empty() {
            return moves;
        }

        let min_px = cells.iter().map(|(x, _)| *x as i32).min().unwrap();
        let max_px = cells.iter().map(|(x, _)| *x as i32).max().unwrap();
        let min_py = cells.iter().map(|(_, y)| *y as i32).min().unwrap();
        let max_py = cells.iter().map(|(_, y)| *y as i32).max().unwrap();

        let min_x = -min_px;
        let min_y = -min_py;
        let max_x = self.width as i32 - max_px;
        let max_y = self.height as i32 - max_py;

        for y in min_y..max_y {
            for x in min_x..max_x {
                let mut overlaps = 0;

                'candidate: {
                for &(px, py) in &cells {
                    let bx = x + px as i32;
                    let by = y + py as i32;

                    if bx < 0 || by < 0 || bx as usize >= self.width || by as usize >= self.height {
                        break 'candidate;
                    }

                    let c = self.grid[by as usize][bx as usize];

                    if opponent.owns(c) {
                        break 'candidate;
                    }

                    if me.owns(c) {
                        overlaps += 1;
                        if overlaps > 1 {
                            break 'candidate;
                        }
                    }
                }

                if overlaps == 1 {
                    moves.push((x, y));
                }
                }
            }
        }

        moves
    }
}
