pub mod buttons;
pub mod render;

use crate::game;

pub struct MainMenu {
    pub items: Vec<MenuItem>,
    pub title: String,
}

impl MainMenu {
    pub fn new(title: String, items: Vec<MenuItem>) -> Self {
        Self { title, items }
    }

    pub fn on_click_item(&self, game: &mut game::Game, index: usize) {
        let state = &self.items[index].state_for_change;

        game.change_screen(state);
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

pub fn get_main_menu() -> MainMenu {
    MainMenu::new(
        "Main Menu".to_string(),
        vec![
            MenuItem::new("Start Game", game::GameState::Game),
            MenuItem::new("Options", game::GameState::Options),
            MenuItem::new("Exit", game::GameState::Exiting),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, GameState};

    fn get_game_in_menu_state() -> Game {
        Game {
            current_screen: GameState::Menu,
        }
    }

    #[test]
    fn clicking_menu_item_switches_to_correct_state() {
        let mut game = get_game_in_menu_state();

        let menu = get_main_menu();

        menu.on_click_item(&mut game, 0);

        assert_eq!(game.current_screen, GameState::Game);

        menu.on_click_item(&mut game, 1);
        assert_eq!(game.current_screen, GameState::Options);

        menu.on_click_item(&mut game, 2);
        assert_eq!(game.current_screen, GameState::Exiting);
    }
}
