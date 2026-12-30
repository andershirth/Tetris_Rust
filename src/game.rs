
use std::collections::VecDeque;

use macroquad:: prelude::*;

use crate::board::ROWS;
use crate::layout;
use crate::piece;
use crate::board;
use crate::piece::PieceKind;


pub struct Game {
    piece: piece::Piece,
    vec_pieces: VecDeque<PieceKind>,
    next_piece: piece::PieceKind,
    board: board::Board,

    pub score: i64,

    timer: f32,
    speed: f32,
    tick_speed: f32,
    vert_tick: f32,
    hor_tick: f32,

    game_over: bool,
}

impl Game {
    pub fn new() -> Self {
        let mut pieces = piece::Piece::new_piece_vec();
        let piece = piece::Piece::new(&mut pieces);
        let next_piece = piece::Piece::next(&pieces);
        Game{
            piece: piece, 
            vec_pieces: pieces,
            next_piece: next_piece,
            board: board::Board::new(),
            score: 0,
            timer: get_time() as f32,
            speed: 0.5,
            tick_speed: 0.1,
            vert_tick: get_time() as f32,
            hor_tick: get_time() as f32,
            game_over: false,
        }
    }

    /// # Steps
    /// 
    /// ### User input
    /// 
    /// 1. Check input:
    ///     * Left
    ///     * Right
    ///     * Rotation
    ///     * Down (Later)
    /// 
    /// 2. Call `is_wall()` with the proposed position and cell positions 
    /// 
    /// 3. Call `is_floor_ceil()` with the proposed position and cell positions
    /// 
    /// 4. Call `is_board()` with the proposed position and cell positions
    ///     * If returned true after a rotation call `find_open_space()`
    /// 
    /// 5. If any of these return true, the position and rotation stays unchanged
    /// 
    /// ### Game Tick
    /// 
    /// After user input the game tick is checked
    /// 
    /// 1. Check timer value and decide whether to move piece down or not.
    /// 
    /// 2. Move piece down:
    ///     * Create copy of position and check if down is valid
    ///         (Invalid move)
    ///         - Place piece in board 
    ///         - Check rows if they should be deleted
    ///         - Add to score
    ///         - Replace with sidebar piece
    ///         - Create new piece for sidebar
    ///         - Check if speed should increase
    ///         
    ///         (Valid move)
    ///         - Change piece's position to the new one
    /// 
    ///     * Reset timer (Should be last so it doesnt continue if there is a lag)
    /// 
    /// 
    pub fn update(&mut self) -> bool {
        // Update Game states

        // Quit if Enter is pressed 
        if is_key_pressed(KeyCode::Escape) {
            return true; 

        } 
        if is_key_down(KeyCode::Left){
            if self.hor_tick + self.tick_speed < get_time() as f32 {
                self.move_hor((-1, 0));
                self.hor_tick = get_time() as f32;
            }

        } else if is_key_down(KeyCode::Right){
            if self.hor_tick + self.tick_speed < get_time() as f32 {
                self.move_hor((1, 0));
                self.hor_tick = get_time() as f32;
            }
        } 
        if is_key_down(KeyCode::Down){
            if self.vert_tick + self.tick_speed < get_time() as f32 {
                self.move_vert();
                self.vert_tick = get_time() as f32;
            }
        }
        if is_key_pressed(KeyCode::Z) {
           self.try_rotate(self.piece.anti_clockwise());

        } else if is_key_pressed(KeyCode::X) || is_key_pressed(KeyCode::Up) {
            self.try_rotate(self.piece.clockwise());
        }
        if is_key_pressed(KeyCode::Space) {
            while !self.is_placed(self.piece.position) {
                self.move_vert();
            }
            self.move_vert();
        }
        if self.timer + 0.1 + 3. * self.speed < get_time() as f32 {
            self.move_vert();
        }
        return self.game_over;
    }

    pub fn draw(&mut self, layout: &mut layout::Layout) {
        // Draw elements of the game
        clear_background(BLACK);
        // Draw layout
        let mut w = screen_width();
        let mut h = screen_height();
        self.shadow(layout);
        layout.update(&mut w, &mut h);
        layout.draw_next(self.next_piece);
        self.piece.draw(layout);
        self.board.draw(layout);
        layout.draw_score(self.score);
    }
    pub fn shadow(&self, layout: &layout::Layout) {
        let mut pos = self.piece.position;
        while !self.is_placed(pos) {
            pos.1 += 1;
        }
        self.piece.draw_shadow(pos, layout);
    }

    pub fn move_vert(&mut self) {
        if self.is_placed(self.piece.position) {
            self.board.place(self.piece.cells, self.piece.position, self.piece.kind.color());
            self.check_row();
            self.piece = piece::Piece::new(&mut self.vec_pieces);
            self.score += 100;
            self.speed *= 0.98;
            if self.speed < 0.05 {
                self.speed = 0.05;
            }
            if self.is_game_over(){
                return
            }
            if self.vec_pieces.len() < 3 {
                self.vec_pieces.extend(piece::Piece::new_piece_vec());
            }
            self.next_piece = piece::Piece::next(&self.vec_pieces);
            
        } else {
            let new_pos = (self.piece.position.0, self.piece.position.1 + 1);
            self.piece.change_position(new_pos);
        }
        self.timer = get_time() as f32;
    }

    pub fn move_hor(&mut self, direction: (i32, i32)) {
        // Change in horizontal position doesnt need any other checks
        // than is_wall and is_board
        let new_pos = (self.piece.position.0 + direction.0,
            self.piece.position.1 + direction.1);

        if self.is_wall(new_pos, self.piece.cells).iter().any(|x| *x) ||
            self.board.is_board(new_pos, self.piece.cells){
            return
        } else {
            self.piece.change_position(new_pos);
        }
    }

    pub fn is_placed(&self, pos: (i32, i32)) -> bool {
        // Returns true if piece is placed

        self.piece.cells.iter().any(
            |&(x, y)| 
            y + pos.1 + 1 >= ROWS as i32 ||
            self.board.cells[(y + pos.1 + 1) as usize]
                [(x + pos.0) as usize].0
        )
    }

    pub fn is_floor_ceil(&self, pos: (i32, i32), cells: [(i32, i32); 4]) -> [bool; 2] {
        // Return true if part of piece is below/above board y limit

        let coll_c = cells.iter().any(
            |&(_x, y)| y + pos.1 < 0 );

        let coll_f = cells.iter().any(
            |&(_x, y)| y + pos.1 >= board::ROWS as i32);
        [coll_c, coll_f]
    }

    pub fn is_wall(&self, pos: (i32, i32), cells: [(i32, i32); 4]) -> [bool; 2] {
        // Returns true if part of piece is right or left of x limit

        let coll_l = cells.iter().any(
            |&(x, _y)| x + pos.0 < 0 );

        let coll_r = cells.iter().any(
            |&(x, _y)| x + pos.0 >= board::COLS as i32);
        [coll_l, coll_r]
    }

    pub fn adj_wall_hit(&self, pos: (i32, i32)) -> (i32, i32) {
        
        pos
    }

    /// # Returns:
    /// new position of piece after rotation where it has no collision
    /// 
    /// Caller needs to check if `position` is returned or not, if returned
    /// the rotation should be cancelled.
    pub fn find_open_space(&self, position: (i32, i32), 
        cells: [(i32, i32); 4]) -> (i32, i32) {

        let dirs = [
        (-1,  0), // Left
        ( 1,  0), // Right
        ( 0,  1), // Down
        ( 0, -1), // Up
        ];

        for dir in dirs.iter() {
            let pos = (position.0 + dir.0, 
                position.1 + dir.1);
            if !self.is_wall(pos, cells).iter().any(|x| *x) && 
                    !self.is_floor_ceil(pos, cells).iter().any(|x| *x) &&
                    !self.board.is_board(pos, cells) {
                return pos;
            }
        
            if self.piece.kind == piece::PieceKind::I {
                let pos = (pos.0 + dir.0*2, 
                    pos.1 + dir.1*2);
                if !self.is_wall(pos, cells).iter().any(|x| *x) && 
                    !self.is_floor_ceil(pos, cells).iter().any(|x| *x) &&
                    !self.board.is_board(pos, cells) {
                return pos;
                }
            }
        }
        position
    }

    pub fn try_rotate(&mut self, new_cells: [(i32, i32); 4]) {
         
        let wall = self.is_wall(self.piece.position, new_cells);
        let floor_ceil = self.is_floor_ceil(
            self.piece.position, new_cells);

        if wall.iter().any(|x| *x)  
            || floor_ceil.iter().any(|x| *x)
            || self.board.is_board(self.piece.position, new_cells){

            let new_pos = self.find_open_space(self.piece.position, new_cells);
            if new_pos != self.piece.position {
                self.piece.change_position(new_pos);
                self.piece.change_rotation(new_cells);
            }
        } else {
            self.piece.change_rotation(new_cells);
        }
    }

    pub fn check_row(&mut self) {
        let vec = self.board.check_row();
        if vec.len() >= 1 {
            self.score += ((500. * vec.len().pow(2) as f64 * (1. / self.speed) as f64) as i64 / 100) * 100; 
            self.board.clear_row(vec);
        }
    }

    pub fn is_game_over(&mut self) -> bool {
        self.game_over = self.board.is_board(self.piece.position, self.piece.cells);
        return self.game_over;
    }
} 

