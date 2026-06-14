use raylib::{ffi::CSSPalette, prelude::*};

use crate::game;
use crate::menu;
use crate::menu::buttons;

fn draw_background(d: &mut RaylibDrawHandle) {
    d.clear_background(Color::PALETURQUOISE);
}

const TITLE_HEIGHT: i32 = 50;
const TITLE_Y_POS: i32 = 50;
const TITLE_Y_MARGIN_BOT: i32 = 100;

fn draw_title(d: &mut RaylibDrawHandle, m: &menu::MainMenu) {
    let title_width = d.measure_text(&m.title, TITLE_HEIGHT);

    d.draw_text(
        &m.title,
        d.get_render_width() / 2 - title_width / 2,
        TITLE_Y_POS,
        TITLE_HEIGHT,
        Color::GREY,
    );
}

fn draw_buttons(d: &mut RaylibDrawHandle, g: &mut game::Game, m: &menu::MainMenu) {
    let start_pos = TITLE_Y_POS + TITLE_HEIGHT + TITLE_Y_MARGIN_BOT;

    for i in 0..m.items.len() {
        let was_clicked = {
            let item = &m.items[i];
            buttons::show_button(d, item, start_pos, i)
        };

        if was_clicked {
            m.on_click_item(g, i);
        }
    }
}

fn draw_foreground(d: &mut RaylibDrawHandle, g: &mut game::Game, m: &menu::MainMenu) {
    draw_title(d, m);
    draw_buttons(d, g, m);
}

pub fn show_menu(d: &mut RaylibDrawHandle, g: &mut game::Game, m: &mut menu::MainMenu) {
    draw_background(d);
    draw_foreground(d, g, m);
}
