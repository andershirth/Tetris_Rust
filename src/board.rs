
use macroquad::prelude::*;

use crate::layout;

pub const COLS: usize = 10;
pub const COLS_F: f32 = COLS as f32;

pub const ROWS: usize = 20;
pub const ROWS_F: f32 = ROWS as f32;


#[derive(Default, Debug)]
pub struct Board {
    // Memory of the board state
    pub cells: [[(bool, Color); COLS]; ROWS],
}

impl Board {
    pub fn new() -> Self {
        let mut new_board = Board::default();
        for row in 0..ROWS {
            for col in 0..COLS {
                new_board.cells[row][col] = (false, BLACK);
            }
        }
        new_board
    }

    pub fn is_board(&self, pos: (i32, i32), cells: [(i32, i32); 4]) -> bool {
        // Returns true if any piece cells have collision
        cells.iter().any(
            |&(x, y)| self.cells[
                (y + pos.1) as usize][
                (x + pos.0) as usize].0
        )
    }

    pub fn place(&mut self, piece: [(i32, i32); 4], pos: (i32, i32), color: Color) {
        for cell in piece.iter() {
            self.cells[(cell.1 + pos.1) as usize][(cell.0 + pos.0) as usize] = (true, color);
        }
    }

    pub fn draw(&self, layout: &layout::Layout) {
        for (row, line) in self.cells.iter().enumerate() {
            for (col, &(filled, color)) in line.iter().enumerate() {
                if !filled {
                    continue;
                }
                let (x, y) = layout.cell_pos(col as i32, row as i32);
                draw_rectangle(x, y, layout.cell_size, layout.cell_size, color);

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
        
    }
    pub fn check_row(&mut self) -> Vec<usize> {
        let mut vec = Vec::new();
        for row in (0..ROWS).rev() {
            
            if self.cells[row].iter().all(|&(filled, _)| filled) {
                vec.push(row);
            }
        }
        vec
    }

    pub fn clear_row(&mut self, vec: Vec<usize>) {
        for row in vec.iter() {
            self.cells[*row] = [(false, BLACK); COLS];
            }
        self.move_rows();
    }

    pub fn move_rows(&mut self) {
        let mut write = ROWS;
        for read in (0..ROWS).rev() {
            if self.cells[read].iter().all(|&(filled, _)| !filled) {
                continue;
            }   
            write -= 1;
            self.cells[write] = self.cells[read];
        }
        for row in 0..write {
            self.cells[row] = [(false, BLACK); COLS];
        }
    }
}

