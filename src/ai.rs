use crate::board::Board;
use crate::piece::Piece;
use crate::player::Player;

pub struct FillerAi {
    pub board: Board,
    pub me: Player,
    pub opponent: Player,
    pub piece: Piece,
}

impl FillerAi {
    pub fn new(player_number: u8) -> Self {
        let opponent_number = if player_number == 1 { 2 } else { 1 };
        Self {
            board: Board::new(0, 0, Vec::new()),
            me: Player::new(player_number),
            opponent: Player::new(opponent_number),
            piece: Piece::new(0, 0, Vec::new()),
        }
    }

    pub fn update_board(&mut self, width: usize, height: usize, grid: Vec<Vec<char>>) {
        self.board = Board::new(width, height, grid);
    }

    pub fn update_piece(&mut self, piece: Piece) {
        self.piece = piece;
    }

    pub fn find_best_move(&self) -> Option<(i32, i32)> {
        let moves = self
            .board
            .find_valid_placements(&self.piece, &self.me, &self.opponent);
        if moves.is_empty() {
            return None;
        }

        let opp_sources = self.collect_cells(&self.opponent, &self.board.grid);
        let my_sources = self.collect_cells(&self.me, &self.board.grid);
        let my_dist = self.board.bfs_distances_blocked(
            &my_sources,
            &[self.opponent.territory, self.opponent.last_placed],
        );
        let opp_dist = self
            .board
            .bfs_distances_blocked(&opp_sources, &[self.me.territory, self.me.last_placed]);
        let current_gap = self.min_distance_between(&my_sources, &opp_sources);
        moves.into_iter().max_by_key(|&(x, y)| {
            self.score_move(x, y, current_gap, &my_dist, &opp_dist, &opp_sources)
        })
    }

    fn collect_cells(&self, player: &Player, grid: &[Vec<char>]) -> Vec<(usize, usize)> {
        (0..self.board.height)
            .flat_map(|y| (0..self.board.width).map(move |x| (x, y)))
            .filter(|&(x, y)| player.owns(grid[y][x]))
            .collect()
    }

    fn score_move(
        &self,
        px: i32,
        py: i32,
        current_gap: i32,
        my_dist: &[Vec<i32>],
        opp_dist: &[Vec<i32>],
        opp_sources: &[(usize, usize)],
    ) -> i32 {
        let mut placed_cells = Vec::new();
        let mut new_cells = Vec::new();
        for (dx, dy) in self.piece.cells() {
            let bx = px + dx as i32;
            let by = py + dy as i32;
            if bx >= 0
                && by >= 0
                && (bx as usize) < self.board.width
                && (by as usize) < self.board.height
            {
                let bx = bx as usize;
                let by = by as usize;
                if self.board.grid[by][bx] == '.' {
                    new_cells.push((bx, by));
                }
                placed_cells.push((bx, by));
            }
        }

        let new_gap = self.min_distance_between(&placed_cells, &opp_sources);
        let center_score = self.center_score(&placed_cells);
        let mobility = self.empty_neighbors(&self.board, &placed_cells);
        let pressure = self.opponent_pressure(&self.board, &placed_cells);
        let piece_cells = placed_cells.len() as i32;
        let heat_cost = new_cells
            .iter()
            .map(|&(x, y)| {
                let dist = opp_dist[y][x];
                if dist == i32::MAX {
                    self.min_distance_between(&[(x, y)], opp_sources)
                } else {
                    dist
                }
            })
            .sum::<i32>();
        let territory_score = new_cells
            .iter()
            .map(|&(x, y)| match (my_dist[y][x], opp_dist[y][x]) {
                (md, od) if md != i32::MAX && (od == i32::MAX || md < od) => 80,
                (md, od) if od != i32::MAX && (md == i32::MAX || od < md) => -80,
                (md, _) if md != i32::MAX => 20,
                _ => 0,
            })
            .sum::<i32>();
        let chase_weight = if current_gap > 10 { 800 } else { 220 };

        -heat_cost * chase_weight - new_gap * 350
            + territory_score
            + mobility * 4
            + piece_cells * 25
            + pressure * 120
            + center_score
    }

    fn min_distance_between(&self, a: &[(usize, usize)], b: &[(usize, usize)]) -> i32 {
        a.iter()
            .flat_map(|&(ax, ay)| {
                b.iter().map(move |&(bx, by)| {
                    (ax as i32 - bx as i32).abs() + (ay as i32 - by as i32).abs()
                })
            })
            .min()
            .unwrap_or(i32::MAX / 4)
    }

    fn center_score(&self, cells: &[(usize, usize)]) -> i32 {
        let cx = self.board.width as i32 / 2;
        let cy = self.board.height as i32 / 2;
        -cells
            .iter()
            .map(|&(x, y)| (x as i32 - cx).abs() + (y as i32 - cy).abs())
            .min()
            .unwrap_or(0)
    }

    fn empty_neighbors(&self, board: &Board, cells: &[(usize, usize)]) -> i32 {
        let mut count = 0;
        for &(x, y) in cells {
            for (nx, ny) in neighbors(board.width, board.height, x, y) {
                if board.grid[ny][nx] == '.' {
                    count += 1;
                }
            }
        }
        count
    }

    fn opponent_pressure(&self, board: &Board, cells: &[(usize, usize)]) -> i32 {
        let mut count = 0;
        for &(x, y) in cells {
            for (nx, ny) in neighbors(board.width, board.height, x, y) {
                if self.opponent.owns(board.grid[ny][nx]) {
                    count += 1;
                }
            }
        }
        count
    }
}

fn neighbors(width: usize, height: usize, x: usize, y: usize) -> Vec<(usize, usize)> {
    let mut result = Vec::with_capacity(4);
    if x > 0 {
        result.push((x - 1, y));
    }
    if x + 1 < width {
        result.push((x + 1, y));
    }
    if y > 0 {
        result.push((x, y - 1));
    }
    if y + 1 < height {
        result.push((x, y + 1));
    }
    result
}
