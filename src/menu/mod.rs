pub mod render;

use raylib::{
    ffi::{CSSPalette, Rectangle},
    prelude::*,
};

use crate::game;

pub struct Menu<'a> {
    pub items: Vec<MenuItem>,
    pub title: String,
    pub game: &'a mut game::Game,
}

impl<'a> Menu<'a> {
    pub fn new(title: String, items: Vec<MenuItem>, game: &'a mut game::Game) -> Self {
        Self { title, items, game }
    }

    pub fn on_click_item(&mut self, index: usize) {
        let state = &self.items[index].state_for_change;
        self.game.change_screen(state);
    }
}

pub struct MenuItem {
    pub label: String,
    pub state_for_change: game::GameState,
}

impl MenuItem {
    pub fn new(label: impl Into<String>, state: game::GameState) -> Self {
        Self {
            label: label.into(),
            state_for_change: state,
        }
    }
}

pub fn get_main_menu(gm: &mut game::Game) -> Menu {
    Menu {
        title: "Main Menu".to_string(),
        items: vec![
            MenuItem::new("Start Game", game::GameState::Game),
            MenuItem::new("Options", game::GameState::Options),
            MenuItem::new("Exit", game::GameState::Exiting),
        ],
        game: gm,
    }
}
