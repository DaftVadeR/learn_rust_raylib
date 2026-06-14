use raylib::prelude::*;

mod game;
mod menu;
mod play;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(1280, 720)
        .title("Game")
        .vsync()
        .borderless_windowed_mode()
        .build();

    let mut game = game::Game {
        current_screen: game::GameState::Menu,
    };

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        match game.current_screen {
            game::GameState::Game => {
                play::run_default_game(&mut d);
            }
            game::GameState::Menu => {
                let mut main_menu = menu::get_main_menu();

                menu::render::show_menu(&mut d, &mut game, &mut main_menu);
            }
            game::GameState::Options => {
                d.clear_background(Color::YELLOW);
            }
            game::GameState::Exiting => {
                break;
            }
        }
    }
}
