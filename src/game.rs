pub struct Game {
    pub current_screen: GameState,
}

impl Game {
    pub fn change_screen(&mut self, screen: &GameState) {
        self.current_screen = screen.clone();
    }
}

#[derive(Clone, Debug)]
pub enum GameState {
    Menu,
    Game,
    Options,
    Exiting,
}
