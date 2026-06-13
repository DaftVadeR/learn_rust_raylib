use raylib::prelude::*;

mod game;
mod menu;

fn main() {
    let (mut rl, thread) = raylib::init().size(800, 450).title("Game").build();

    let mut game = game::Game {
        current_screen: game::GameState::Menu,
    };

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);

        // d.clear_background(Color::BLUE);

        println!("Current screen: {:?}", game.current_screen);

        match game.current_screen {
            game::GameState::Game => {
                d.clear_background(Color::GREEN);
            }
            game::GameState::Menu => {
                let mut main_menu = menu::get_main_menu(&mut game);

                menu::render::show_menu(&mut d, &mut main_menu);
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
