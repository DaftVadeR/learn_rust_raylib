use raylib::prelude::*;

pub mod level;
pub mod player;

pub fn run_default_game(d: &mut RaylibDrawHandle) {
    d.clear_background(raylib::prelude::Color::BLACK);

    player::draw_player();
    level::draw_level();
}
