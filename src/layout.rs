/*
Board size:
----------------------------------
Actual game window: 

Width:  10 cells
Height: 20 cells

---------------------------------
Score and next piece window:

(Longest piece is 4 cells)

Width:  4  cells
Height: 20 cells

Padding between piece and wall: 1 cell

Total size:

Width:  4 + 2 cells
Height: 20 cells
--------------------------------

Total game dimensions:

Width: 10 + 4 + 2 cells
Height: 20 cells
---------------------------------

Window dimensions:

Padding: 1 cell

Width:  18 cells
Height: 22 cells 
---------------------------------------

Cell size:

cell_size = min(window_width()/18, window_height/22) (floored)

Then board size becomes:

width: cell_size * 16
height = cell_size * 20


Then center the board:

padding_width = (window_width - 16*cell_size) / 2
padding_height = (window_height - 20*cell_size) / 2



*/
use crate::{board::{self, COLS_F, ROWS_F}, piece::PieceKind};
use macroquad::{miniquad::window::set_window_size, prelude::*};

pub const SIDEBAR_W: usize = 6;
pub const SIDEBAR_WF: f32 = SIDEBAR_W as f32;
pub const MARGIN_CELL: f32 = 1.;

pub const WIDTH: f32 = SIDEBAR_WF + MARGIN_CELL*2. + board::COLS_F;
pub const HEIGHT: f32 = board::ROWS_F + MARGIN_CELL*2.;

pub const MIN_CELL: f32 = 5.;
pub const MIN_WINDOW_W: f32 = MIN_CELL*WIDTH;
pub const MIN_WINDOW_H: f32 = MIN_CELL*HEIGHT;


pub struct Layout {
    pub cell_size: f32,
    width: f32,
    height: f32,
    col_offset: f32,
    row_offset: f32,
    win_w: f32,
    win_h: f32,
}

impl Layout {
    pub fn new() -> Self {
        // Create new layout
        Layout { 
            cell_size: MIN_CELL, 
            width: MIN_WINDOW_W, 
            height: MIN_WINDOW_H,
            col_offset: 0.,
            row_offset: 0.,
            win_w: 0.,
            win_h: 0.,
        }
    }
    pub fn update(&mut self, window_w: &mut f32, window_h: &mut f32) {
        // Calculate cell_size and width, height for the Layout
        if (*window_h != self.win_h) || (*window_w != self.win_w) {

            self.cell_size = (*window_w/WIDTH).min(*window_h/HEIGHT).floor();
            
            if self.cell_size < MIN_CELL {
                self.cell_size = MIN_CELL;
                *window_w = MIN_WINDOW_W;
                *window_h = MIN_WINDOW_H;
                set_window_size(MIN_WINDOW_W as u32, 
                    MIN_WINDOW_H as u32);
            }
        
            self.width = self.cell_size*board::COLS_F;
            self.height = self.cell_size*(board::ROWS_F);

            self.col_offset = ((*window_w - (board::COLS_F + SIDEBAR_WF)*self.cell_size) / 2.).floor();
            self.row_offset = ((*window_h - board::ROWS_F*self.cell_size) / 2.).floor();
            self.win_w = *window_w;
            self.win_h = *window_h;
        }
        self.draw();
    }
    pub fn draw(&self) {
        // Draw the board grid and sidebar

        let bottom = self.row_offset + self.height;
        let mut x_line = self.col_offset;
        // Draw vertical grid lines
        for _ in 1..board::COLS {
            x_line += self.cell_size;
            draw_line(
                x_line, 
                self.row_offset, 
                x_line, 
                bottom, 
                1., 
                WHITE
            );
        }

        let right_side = self.col_offset + self.width;
        let mut y_line = self.row_offset;
        // Draw horizontal grid lines
        for _ in 1..board::ROWS {
            y_line += self.cell_size;
            draw_line(
                self.col_offset, 
                y_line, 
                right_side, 
                y_line, 
                1., 
                WHITE
            );
        }

        // Board rectangle
        draw_rectangle_lines(
            self.col_offset, 
            self.row_offset, 
            self.width, 
            self.height, 
            3., 
            BLUE
        );

        // Sidebar rectangle
        draw_rectangle_lines(
            self.width + self.col_offset,
            self.row_offset, 
            SIDEBAR_WF * self.cell_size, 
            self.height, 
            3., 
            BLUE
        );
    }
    pub fn draw_next(&self, next_piece: PieceKind) {
        for cell in next_piece.cells().iter() {
            let (x, y) = self.sidebar_piece(cell.0, cell.1, next_piece);
            draw_rectangle(x, y, self.cell_size, self.cell_size, next_piece.color());

            draw_line(x, y, x + self.cell_size, y, 
                1., BLACK);

            draw_line(x + self.cell_size, y, x + self.cell_size, 
                y + self.cell_size, 1., BLACK);

            draw_line(x, y, x, y + self.cell_size, 
                1., BLACK);

            draw_line(x, y + self.cell_size, x + self.cell_size, 
                y + self.cell_size, 1., BLACK);
        }
    }
    pub fn draw_score(&self, score: i64) {
        let x = self.width + self.col_offset;
        let y = self.row_offset + 3. * self.cell_size;
        let x_score = get_text_center(score.to_string(), None, 
        40, 1., 0.);
        let x_score_text = get_text_center("SCORE", None, 
        40, 1., 0.);

        draw_text("SCORE", 
        (x + (SIDEBAR_WF*self.cell_size) / 2.) - x_score_text.x, 
        y, 
        40., 
        YELLOW
        );

        draw_text(score.to_string(), 
        (x + (SIDEBAR_WF*self.cell_size) / 2.) - x_score.x, 
        y + 40., 
        40., 
        YELLOW
        );
    }
    pub fn cell_pos(&self, col:i32, row:i32) -> (f32, f32) {
        let x = self.col_offset + col as f32 * self.cell_size;
        let y = self.row_offset + row as f32 * self.cell_size;
        return (x, y)
    }
    pub fn sidebar_piece(&self, col: i32, row: i32, piece: PieceKind) -> (f32, f32) {
        let x = self.col_offset + (COLS_F + col as f32 + 
            (SIDEBAR_WF - piece.piece_box() as f32) / 2.) * self.cell_size;
        let y = self.row_offset + (ROWS_F / 2. + row as f32) * self.cell_size;
        return (x, y)
    }

}




