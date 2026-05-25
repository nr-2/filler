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

    pub fn find_best_move(&self) -> Option<(usize, usize)> {
        let moves = self.board.find_valid_placements(&self.piece, &self.me, &self.opponent);
        if moves.is_empty() {
            return None;
        }

        // Opponent distances computed once and reused for all moves
        let opp_sources = self.collect_cells(&self.opponent, &self.board.grid);
        let opp_dist = self.board.bfs_distances(&opp_sources);

        moves.into_iter()
            .max_by_key(|&(x, y)| self.voronoi_score(x, y, &opp_dist))
    }

    fn collect_cells(&self, player: &Player, grid: &[Vec<char>]) -> Vec<(usize, usize)> {
        (0..self.board.height)
            .flat_map(|y| (0..self.board.width).map(move |x| (x, y)))
            .filter(|&(x, y)| player.owns(grid[y][x]))
            .collect()
    }

    fn voronoi_score(&self, px: usize, py: usize, opp_dist: &[Vec<i32>]) -> i32 {
        // Simulate placing the piece
        let mut temp_grid = self.board.grid.clone();
        for (dx, dy) in self.piece.cells() {
            let bx = px + dx;
            let by = py + dy;
            if bx < self.board.width && by < self.board.height {
                temp_grid[by][bx] = self.me.territory;
            }
        }

        // BFS from our territory after placement
        let my_sources = self.collect_cells(&self.me, &temp_grid);
        let temp_board = Board::new(self.board.width, self.board.height, temp_grid);
        let my_dist = temp_board.bfs_distances(&my_sources);

        // +1 for every empty cell we reach first, -1 for every cell opponent reaches first
        let mut score = 0i32;
        for y in 0..self.board.height {
            for x in 0..self.board.width {
                if self.board.grid[y][x] == '.' {
                    let md = my_dist[y][x];
                    let od = opp_dist[y][x];
                    if md != i32::MAX && md < od { score += 1; }
                    else if od != i32::MAX && od < md { score -= 1; }
                }
            }
        }

        score
    }
}