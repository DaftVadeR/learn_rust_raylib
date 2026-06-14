use crate::menu;

use raylib::{ffi::Rectangle, prelude::*};

const BUTTON_BG_COLOR: Color = Color::BLACK;
const BUTTON_TXT_COLOR: Color = Color::WHITE;
const BUTTON_HOVER_BG_COLOR: Color = Color::WHITE;
const BUTTON_HOVER_TXT_COLOR: Color = Color::BLACK;

const LEFT_MARGIN: i32 = 10;

const BUTTON_HEIGHT: i32 = 100;
const BUTTON_WIDTH: i32 = 300;
const BUTTON_PADDING: i32 = 30;
const BUTTON_TXT_HEIGHT: i32 = 20;
const BUTTON_GAP: i32 = 50;

pub fn show_button(
    d: &mut RaylibDrawHandle,
    item: &menu::MenuItem,
    start_pos: i32,
    i: usize,
) -> bool {
    let button_start_y = (start_pos + (i as i32 * (BUTTON_HEIGHT + BUTTON_GAP))) as f32;

    let button_bounds = Rectangle::new(
        LEFT_MARGIN as f32,
        button_start_y,
        BUTTON_WIDTH as f32,
        BUTTON_HEIGHT as f32,
    );

    let is_hovered = is_hovered(d.get_mouse_position(), &button_bounds);
    let was_clicked = is_hovered && d.is_mouse_button_released(MouseButton::MOUSE_BUTTON_LEFT);

    draw_button(
        d,
        item,
        button_bounds,
        get_button_bg_color(is_hovered),
        get_button_text_color(is_hovered),
    );

    was_clicked
}

fn is_hovered(mpos: Vector2, button_bounds: &Rectangle) -> bool {
    mpos.x >= button_bounds.x
        && mpos.x <= button_bounds.x + button_bounds.width
        && mpos.y >= button_bounds.y
        && mpos.y <= button_bounds.y + button_bounds.height
}

fn get_button_bg_color(is_hovered: bool) -> Color {
    if is_hovered {
        BUTTON_HOVER_BG_COLOR
    } else {
        BUTTON_BG_COLOR
    }
}

fn get_button_text_color(is_hovered: bool) -> Color {
    if is_hovered {
        BUTTON_HOVER_TXT_COLOR
    } else {
        BUTTON_TXT_COLOR
    }
}

fn draw_button(
    d: &mut RaylibDrawHandle,
    item: &menu::MenuItem,
    button_bounds: Rectangle,
    bg_color: Color,
    txt_color: Color,
) {
    d.draw_rectangle_rec(button_bounds, bg_color);

    d.draw_text(
        &item.label,
        LEFT_MARGIN + BUTTON_PADDING,
        (button_bounds.y + (BUTTON_PADDING as f32 + BUTTON_TXT_HEIGHT as f32 / 2.0)) as i32,
        BUTTON_TXT_HEIGHT,
        txt_color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn button_bounds() -> Rectangle {
        Rectangle::new(10.0, 100.0, 300.0, 100.0)
    }

    #[test]
    fn cursor_inside_button_is_hovered() {
        let cursor = Vector2::new(150.0, 150.0);
        assert!(is_hovered(cursor, &button_bounds()));
    }

    #[test]
    fn cursor_outside_button_is_not_hovered() {
        // Up and to the left of the button.
        let cursor = Vector2::new(5.0, 50.0);
        assert!(!is_hovered(cursor, &button_bounds()));
    }

    #[test]
    fn cursor_on_button_edges_is_hovered() {
        let bounds = button_bounds();
        // The bounds are inclusive, so the corners count as hovered.
        assert!(is_hovered(Vector2::new(10.0, 100.0), &bounds)); // top-left
        assert!(is_hovered(Vector2::new(310.0, 200.0), &bounds)); // bottom-right
    }

    #[test]
    fn cursor_just_past_edge_is_not_hovered() {
        let bounds = button_bounds();
        assert!(!is_hovered(Vector2::new(310.1, 150.0), &bounds)); // just right of edge
        assert!(!is_hovered(Vector2::new(150.0, 200.1), &bounds)); // just below edge
    }
}
