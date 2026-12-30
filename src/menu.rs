
use macroquad::prelude::*;


pub struct Menu {
    title_size: u16,
    sub_title_size: u16,
    text_size: u16,
    large_text: u16,
    title_space: f32,
}

impl Menu {
    pub fn new() -> Self {
        Menu { 
            title_size: 70,
            sub_title_size: 55,
            text_size: 40,
            large_text: 45,
            title_space: 20., 
        }
    }

    pub fn display(&self) {
        let menu = "MENU";
        let start = " START - [ENTER]";
        let quit = "QUIT - [ESC]";
        let controls = "CONTROLS";
        let rotate = "ROTATE -   Z & X";
        let move_ = "     MOVE - ARROW KEYS";

        let c_menu = get_text_center(menu, None, self.title_size, 
            1.0, 0.);
        let c_start = get_text_center(start, None, self.large_text, 
            1.0, 0.);
        let c_quit = get_text_center(quit, None, self.large_text, 
            1.0, 0.);
        let c_controls = get_text_center(controls, None, self.sub_title_size, 
            1.0, 0.);
        let c_rotate = get_text_center(rotate, None, self.text_size, 
            1.0, 0.);
        let c_move = get_text_center(move_, None, self.text_size, 
            1.0, 0.);
        
        clear_background(BLACK);
        
        draw_text(menu, 
            screen_width() / 2. - c_menu.x, 
            screen_height() * 0.15 - c_menu.y, 
            self.title_size as f32, 
            YELLOW);

        draw_text(start, 
            screen_width() / 2. - c_start.x, 
            screen_height() * 0.3 - c_start.y, 
            self.large_text as f32, 
            YELLOW);

        draw_text(quit, 
            screen_width() / 2. - c_quit.x, 
            screen_height() * 0.4 - c_quit.y, 
            self.large_text as f32, 
            YELLOW);

        draw_text(controls, 
            screen_width() / 2. - c_controls.x, 
            screen_height() * 0.6 - c_controls.y, 
            self.sub_title_size as f32, 
            YELLOW);

        draw_text(rotate, 
            screen_width() / 2. - c_rotate.x, 
            screen_height() * 0.73 - c_rotate.y, 
            self.text_size as f32, 
            YELLOW);

        draw_text(move_, 
            screen_width() / 2. - c_move.x, 
            screen_height() * 0.81 - c_move.y, 
            self.text_size as f32, 
            YELLOW);
    }
}