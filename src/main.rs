#![allow(dead_code)]


mod game;
mod piece;
mod board;
mod layout;
mod game_over;
mod menu;

use macroquad::{prelude::*, miniquad::conf::Icon};
use game::Game;
use layout::Layout;
use menu::Menu;

enum AppState{
    Quit,
    Menu,
    Playing,
    GameOver,
}

fn default_window() -> Conf {

    let mut conf = Conf::default();
    conf.icon = Some( Icon {
    small: *include_bytes!("../assets/icon_16.rgba"),
    medium: *include_bytes!("../assets/icon_32.rgba"),
    big: *include_bytes!("../assets/icon_64.rgba"),
    });
    conf.window_title = String::from("Tetris");
    conf.window_width = 1000;
    conf.window_height = 1200;
    conf.window_resizable = true;
    return conf;
}

#[macroquad::main(default_window)]
async fn main() {
    let mut game = Game::new();
    let mut state = AppState::Menu;
    let mut layout = Layout::new();
    let menu = Menu::new();
    let game_over = game_over::GameOver::new();

    rand::srand(macroquad::miniquad::date::now() as u64);
    loop {
        match state {
            AppState::Menu => {
                menu.display();
                if is_key_pressed(KeyCode::Enter) {
                    game = Game::new();
                    state = AppState::Playing;
                }
                else if is_key_pressed(KeyCode::Escape) {
                    state = AppState::Quit;
                }
            }
            AppState::Playing => {
                if game.update() {
                    state = AppState::GameOver;
                }
                game.draw(&mut layout);
            }
            AppState::GameOver => {
                game_over.display(game.score);

                if is_key_pressed(KeyCode::Enter) {
                    game = Game::new();
                    state = AppState::Playing;
                }
                else if is_key_pressed(KeyCode::M) {
                    state = AppState::Menu;
                }
            }
            AppState::Quit => {
                break;
            }
            
        }
        next_frame().await;
    }
}

