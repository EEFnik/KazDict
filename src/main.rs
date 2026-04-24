mod data;
mod db;
mod sm2;
mod ui;

use anyhow::Result;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use dirs::data_dir;
use ratatui::{Terminal, backend::CrosstermBackend};
use rusqlite::Connection;
use std::io;

use ui::app_state::{AppState, Screen};
use ui::{events, render};

fn main() -> Result<()> {
    let db_path = data_dir()
        .expect("cannot find data dir")
        .join("KazDict")
        .join("data.db");
    std::fs::create_dir_all(db_path.parent().unwrap())?;
    let conn = Connection::open(&db_path)?;
    db::init(&conn)?;
    db::seed(&conn)?;

    let mut state = AppState::new();
    state.queue = db::get_due_cards(&conn, &[], 50)?;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut term = Terminal::new(backend)?;

    loop {
        term.draw(|frame| render::draw(frame, &state))?;

        events::handle(&mut state, &conn)?;

        if state.screen == Screen::Quit {
            break;
        }
    }

    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen)?;

    Ok(())
}
