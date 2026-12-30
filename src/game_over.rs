
use macroquad::prelude::*;


pub struct GameOver {
    title_size: u16,
    sub_title_size: u16,
    text_size: u16,
    title_space: f32,
    sub_title_space: f32,
}

impl GameOver {
    pub fn new() -> Self {
        GameOver { 
            title_size: 60,
            sub_title_size: 50,
            text_size: 40,
            title_space: 20.,
            sub_title_space: 10., 
        }
    }

    pub fn display(&self, score: i64) {
        let game_over = "GAME OVER";
        let score_text = "SCORE";
        let restart = "RESTART - [ENTER]";
        let menu = "MENU - [M] ";

        let c_game_over = get_text_center(game_over, None, self.title_size, 
            1.0, 0.);
        let c_score = get_text_center(score.to_string(), None, self.sub_title_size, 
            1.0, 0.);
        let c_score_text = get_text_center(score_text, None, self.sub_title_size, 
            1.0, 0.);
        let c_restart = get_text_center(restart, None, self.sub_title_size, 
            1.0, 0.);
        let c_menu = get_text_center(menu, None, self.sub_title_size, 
            1.0, 0.);
        clear_background(Color::new(0.3, 0.3, 0.3, 0.3));
        
        draw_text(game_over, 
            screen_width() / 2. - c_game_over.x, 
            screen_height() * 0.3 - c_game_over.y, 
            self.title_size as f32, 
            YELLOW);

        draw_text(score_text, 
            screen_width() / 2. - c_score_text.x, 
            screen_height() * 0.4 - c_score_text.y, 
            self.sub_title_size as f32, 
            YELLOW);

        draw_text(score.to_string(), 
            screen_width() / 2. - c_score.x, 
            screen_height() * 0.47 - c_score.y, 
            self.sub_title_size as f32, 
            YELLOW);

        draw_text(restart, 
            screen_width() / 2. - c_restart.x, 
            screen_height() * 0.6 - c_restart.y, 
            self.sub_title_size as f32, 
            YELLOW);

        draw_text(menu, 
            screen_width() / 2. - c_menu.x, 
            screen_height() * 0.7 - c_menu.y, 
            self.sub_title_size as f32, 
            YELLOW);
    }
}