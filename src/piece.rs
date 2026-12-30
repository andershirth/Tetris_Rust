
use std::collections::VecDeque;

use macroquad::{prelude::*, rand::ChooseRandom};

use crate::layout;

const PIECES: [PieceKind; 7] = [
    PieceKind::J,
    PieceKind::L,
    PieceKind::S,
    PieceKind::Z,
    PieceKind::T,
    PieceKind::I,
    PieceKind::O,
];

#[derive(Clone, Copy, PartialEq)]
pub enum PieceKind {
    J, L, S, Z, T, I, O
}

impl PieceKind {
    pub fn random() -> Self {
        *PIECES.choose().expect("Expected a PieceKind value here!!!")
    }
    pub fn color(&self) -> Color {
        match self {
            PieceKind::J => RED,
            PieceKind::L => BLUE,
            PieceKind::S => GREEN,   
            PieceKind::Z => RED,
            PieceKind::T => PINK,
            PieceKind::I => SKYBLUE,
            PieceKind::O => YELLOW,
        } 
    }

    pub fn piece_box(&self) -> i32 {
        match self {
            PieceKind::J => 3,
            PieceKind::L => 3,
            PieceKind::S => 3,
            PieceKind::Z => 3,
            PieceKind::T => 3,
            PieceKind::I => 4,
            PieceKind::O => 2,
        }
    }

    pub fn cells(&self) -> [(i32, i32); 4] {
        match self {
            PieceKind::J => [
                (0, 0),
                (0, 1),
                (1, 1),
                (2, 1),
            ],
            PieceKind::L => [
                (0, 1),
                (1, 1),
                (2, 1),
                (2, 0),
            ],
            PieceKind::S => [
                (0, 1),
                (1, 1),
                (1, 0),
                (2, 0),
            ],
            PieceKind::Z => [
                (0, 0),
                (1, 0),
                (1, 1),
                (2, 1),
            ],
            PieceKind::T => [
                (0, 1),
                (1, 1),
                (2, 1),
                (1, 0),
            ],
            PieceKind::I => [
                (0, 1),
                (1, 1),
                (2, 1),
                (3, 1),
            ],
            PieceKind::O => [
                (0, 0),
                (0, 1),
                (1, 0),
                (1, 1),
            ],
        }
    }
}


pub struct Piece {
    pub kind: PieceKind,
    pub cells: [(i32, i32); 4],
    pub position: (i32, i32),
    pub dim: i32,
} 


impl Piece {

    pub fn new(pieces: &mut VecDeque<PieceKind>) -> Self {
        let kind = pieces.pop_front().unwrap();
        let n = kind.piece_box();
        let pos = 4 - (n-1)/2;
        let mut y = 1;
        for cell in kind.cells().iter() {
            if cell.1 < y {
                y = cell.1;
            }
        }
        Piece {
            kind: kind,
            cells: kind.cells(),
            position: (pos, -y),
            dim: n,
        }
    }
    pub fn new_piece_vec() -> VecDeque<PieceKind> {
        let mut vec = VecDeque::new();
        let mut bag = PIECES.to_vec();
        bag.shuffle();
        vec.extend(bag);
        vec
    }
    pub fn next(vec: &VecDeque<PieceKind>) -> PieceKind {
        let upcoming: PieceKind = vec.front().copied().unwrap();
        upcoming
    }
    pub fn clockwise(&self) -> [(i32, i32); 4]{
        // Rotate piece clockwise
        let mut cells: [(i32, i32); 4] = self.cells;
        for i in 0..4 {
            cells[i] = (self.dim - 1 - self.cells[i].1, self.cells[i].0)
        }
        cells
    }
    pub fn anti_clockwise(&self) -> [(i32, i32); 4] {
        // Rotate piece anti-clockwise
        let mut cells: [(i32, i32); 4] = self.cells;
        for i in 0..4 {
            cells[i] = (self.cells[i].1, self.dim - 1 - self.cells[i].0)
        }
        cells
    }
    pub fn change_position(&mut self, position: (i32, i32)) {
        self.position = position;
    }

    pub fn change_rotation(&mut self, cells: [(i32, i32); 4]) {
        self.cells = cells;
    }

    pub fn draw(&self, layout: &layout::Layout) {
        for cell in self.cells.iter() {
            let (x, y) = layout.cell_pos(self.position.0 + cell.0, 
                self.position.1 + cell.1);
            draw_rectangle(x, y, 
                layout.cell_size, layout.cell_size, self.kind.color());

            draw_line(x, y, x + layout.cell_size, y, 
                1., BLACK);

            draw_line(x + layout.cell_size, y, x + layout.cell_size, 
                y + layout.cell_size, 1., BLACK);

            draw_line(x, y, x, y+layout.cell_size, 
                1., BLACK);

            draw_line(x, y + layout.cell_size, x + layout.cell_size, 
                y+layout.cell_size, 1., BLACK);
        }
    }
    pub fn draw_shadow(&self, pos: (i32, i32), layout: &layout::Layout) {
        for cell in self.cells.iter() {
            let (x, y) = layout.cell_pos(pos.0 + cell.0, 
                    pos.1 + cell.1);
            draw_rectangle(x, y, 
                layout.cell_size, layout.cell_size, DARKGRAY);
        }
    }
    
}