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
        let moves = self.board.find_valid_placements(&self.piece, &self.me, &self.opponent);
        if moves.is_empty() {
            return None;
        }

        let opp_sources = self.collect_cells(&self.opponent, &self.board.grid);
        let my_sources = self.collect_cells(&self.me, &self.board.grid);
        let current_gap = self.min_distance_between(&my_sources, &opp_sources);
        moves.into_iter()
            .max_by_key(|&(x, y)| self.score_move(x, y, current_gap))
    }

    fn collect_cells(&self, player: &Player, grid: &[Vec<char>]) -> Vec<(usize, usize)> {
        (0..self.board.height)
            .flat_map(|y| (0..self.board.width).map(move |x| (x, y)))
            .filter(|&(x, y)| player.owns(grid[y][x]))
            .collect()
    }

    fn score_move(&self, px: i32, py: i32, current_gap: i32) -> i32 {
        let mut temp_grid = self.board.grid.clone();
        let mut placed_cells = Vec::new();
        let mut new_cells = Vec::new();
        for (dx, dy) in self.piece.cells() {
            let bx = px + dx as i32;
            let by = py + dy as i32;
            if bx >= 0 && by >= 0 && (bx as usize) < self.board.width && (by as usize) < self.board.height {
                let bx = bx as usize;
                let by = by as usize;
                if self.board.grid[by][bx] == '.' {
                    new_cells.push((bx, by));
                }
                temp_grid[by][bx] = self.me.territory;
                placed_cells.push((bx, by));
            }
        }

        let my_sources = self.collect_cells(&self.me, &temp_grid);
        let opp_sources = self.collect_cells(&self.opponent, &temp_grid);
        let temp_board = Board::new(self.board.width, self.board.height, temp_grid);
        let my_dist = temp_board.bfs_distances_blocked(
            &my_sources,
            &[self.opponent.territory, self.opponent.last_placed],
        );
        let opp_dist = temp_board.bfs_distances_blocked(
            &opp_sources,
            &[self.me.territory, self.me.last_placed],
        );

        let mut territory_score = 0i32;
        let mut reachable = 0i32;
        for y in 0..self.board.height {
            for x in 0..self.board.width {
                if self.board.grid[y][x] == '.' {
                    let md = my_dist[y][x];
                    let od = opp_dist[y][x];
                    if md != i32::MAX {
                        reachable += 1;
                    }
                    if md != i32::MAX && (od == i32::MAX || md < od) {
                        territory_score += 3;
                    } else if od != i32::MAX && (md == i32::MAX || od < md) {
                        territory_score -= 3;
                    } else if md != i32::MAX {
                        territory_score += 1;
                    }
                }
            }
        }

        let new_gap = self.min_distance_between(&placed_cells, &opp_sources);
        let center_score = self.center_score(&placed_cells);
        let mobility = self.empty_neighbors(&temp_board, &my_sources);
        let pressure = self.opponent_pressure(&temp_board, &placed_cells);
        let piece_cells = placed_cells.len() as i32;
        let heat_cost = new_cells
            .iter()
            .map(|&cell| self.min_distance_between(&[cell], &opp_sources))
            .sum::<i32>();
        let chase_weight = if current_gap > 10 { 800 } else { 220 };

        -heat_cost * chase_weight
            - new_gap * 350
            + territory_score
            + reachable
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
