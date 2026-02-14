mod game;
mod paddle;
mod ball;
mod frame;
mod brick;

use crossterm::{
    cursor::{Hide, Show},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, stdout};


fn main() -> io::Result<()> {
    // 1. SETUP
    enable_raw_mode()?;
    let mut stdout = stdout();
    execute!(stdout, EnterAlternateScreen, Hide)?;

    // 2. THE GAME WRAPPER
    // We wrap the game logic in a result-handling block so we can cleanup even on error
    let result = game::run_game(&mut stdout);

    // 3. CLEANUP (Crucial!)
    execute!(stdout, Show, LeaveAlternateScreen)?;
    disable_raw_mode()?;

    result
}
