use raylib::{
    ffi::{CSSPalette, Rectangle},
    prelude::*,
};

use crate::menu;

const BUTTON_BG_COLOR: Color = Color::BLACK;
const BUTTON_TXT_COLOR: Color = Color::WHITE;
const BUTTON_HOVER_BG_COLOR: Color = Color::WHITE;
const BUTTON_HOVER_TXT_COLOR: Color = Color::BLACK;

pub fn show_menu(d: &mut RaylibDrawHandle, menu: &mut menu::Menu) {
    d.clear_background(Color::PALETURQUOISE);

    let title_y_pos: i32 = 50;
    let gap_after_title: i32 = 100;

    // font size and height as well
    let title_height = 50;

    let title_width = d.measure_text(&menu.title, title_height);

    d.draw_text(
        &menu.title,
        d.get_render_width() / 2 - title_width / 2,
        title_y_pos,
        title_height,
        Color::GREY,
    );

    let start_pos = title_y_pos + title_height + gap_after_title;

    for i in 0..menu.items.len() {
        let was_clicked = {
            let item = &menu.items[i];
            show_button(d, item, start_pos, i)
        };
        if was_clicked {
            menu.on_click_item(i);
        }
    }
}

fn is_hovered(mpos: Vector2, button_bounds: &Rectangle) -> bool {
    mpos.x >= button_bounds.x
        && mpos.x <= button_bounds.x + button_bounds.width
        && mpos.y >= button_bounds.y
        && mpos.y <= button_bounds.y + button_bounds.height
}

fn get_button_color(is_hovered: bool, mpos: Vector2, button_bounds: &Rectangle) -> (Color, Color) {
    let bg_color = if is_hovered {
        BUTTON_HOVER_BG_COLOR
    } else {
        BUTTON_BG_COLOR
    };

    let txt_color = if is_hovered {
        BUTTON_HOVER_TXT_COLOR
    } else {
        BUTTON_TXT_COLOR
    };

    (bg_color, txt_color)
}

const LEFT_MARGIN: i32 = 10;

const BUTTON_HEIGHT: i32 = 100;
const BUTTON_WIDTH: i32 = 300;
const BUTTON_PADDING: i32 = 30;
const BUTTON_TXT_HEIGHT: i32 = 20;

const GAP_AFTER_BUTTON: i32 = 50;

fn show_button(
    d: &mut RaylibDrawHandle,
    item: &menu::MenuItem,
    start_pos: i32,
    i: usize,
) -> bool {
    let button_start_y = (start_pos + (i as i32 * (BUTTON_HEIGHT + GAP_AFTER_BUTTON))) as f32;

    let button_bounds = Rectangle::new(
        LEFT_MARGIN as f32,
        button_start_y,
        BUTTON_WIDTH as f32,
        BUTTON_HEIGHT as f32,
    );

    let is_hovered = is_hovered(d.get_mouse_position(), &button_bounds);
    let is_clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);

    let was_clicked = is_hovered && is_clicked;

    let btn_colors = get_button_color(is_hovered, d.get_mouse_position(), &button_bounds);

    d.draw_rectangle_rec(button_bounds, btn_colors.0);

    d.draw_text(
        &item.label,
        LEFT_MARGIN + BUTTON_PADDING,
        (button_start_y + (BUTTON_PADDING as f32 + BUTTON_TXT_HEIGHT as f32 / 2.0)) as i32,
        BUTTON_TXT_HEIGHT,
        btn_colors.1,
    );

    was_clicked
}
