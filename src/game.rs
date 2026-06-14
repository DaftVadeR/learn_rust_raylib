#[derive(Debug, Clone)]
pub struct Game {
    pub current_screen: GameState,
}

impl Game {
    pub fn change_screen(&mut self, screen: &GameState) {
        self.current_screen = screen.clone();

        println!("Changed to current screen: {:?}", self.current_screen);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GameState {
    Menu,
    Game,
    Options,
    Exiting,
}
