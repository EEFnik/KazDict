use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyModifiers};

use crate::db;
use crate::sm2;
use crate::ui::app_state::{AppState, MenuItem, Screen, StudyMode};

pub fn handle(state: &mut AppState, conn: &rusqlite::Connection) -> Result<bool> {
    if !event::poll(std::time::Duration::from_millis(100))? {
        return Ok(false);
    }

    let Event::Key(key) = event::read()? else {
        return Ok(false);
    };

    if key.modifiers == KeyModifiers::CONTROL && key.code == KeyCode::Char('c') {
        state.screen = Screen::Quit;
        return Ok(true);
    }

    match state.screen {
        Screen::Menu => handle_menu(state, key.code),
        Screen::LevelSelect => handle_level_select(state, key.code),
        Screen::ModeSelect => handle_mode_select(state, key.code),
        Screen::Study => handle_study(state, key.code),
        Screen::Grade => handle_grade(state, key.code, conn)?,
        Screen::Stats => handle_stats(state, key.code),
        Screen::Quit => {}
    }

    Ok(true)
}

fn handle_menu(state: &mut AppState, key: KeyCode) {
    let items = MenuItem::all();
    match key {
        KeyCode::Char('j') | KeyCode::Down => {
            if state.cursor + 1 < items.len() {
                state.cursor += 1;
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            if state.cursor > 0 {
                state.cursor -= 1;
            }
        }
        KeyCode::Enter => match items[state.cursor] {
            MenuItem::Study => {
                state.cursor = 0;
                state.screen = Screen::LevelSelect;
            }
            MenuItem::Stats => {
                state.cursor = 0;
                state.screen = Screen::Stats;
            }
            MenuItem::Quit => {
                state.screen = Screen::Quit;
            }
        },
        KeyCode::Char('q') => {
            state.screen = Screen::Quit;
        }
        _ => {}
    }
}

fn handle_level_select(state: &mut AppState, key: KeyCode) {
    match key {
        KeyCode::Char(c) if ('1'..='6').contains(&c) => {
            let lvl = c as u8 - b'0';
            if state.levels.contains(&lvl) {
                state.levels.retain(|&l| l != lvl);
            } else {
                state.levels.push(lvl);
                state.levels.sort();
            }
        }
        KeyCode::Char('a') => {
            state.levels = vec![1, 2, 3, 4, 5, 6];
        }
        KeyCode::Char('n') => {
            state.levels.clear();
        }
        KeyCode::Enter => {
            state.cursor = 0;
            state.screen = Screen::ModeSelect;
        }
        KeyCode::Esc => {
            state.cursor = 0;
            state.screen = Screen::Menu;
        }
        _ => {}
    }
}

fn handle_mode_select(state: &mut AppState, key: KeyCode) {
    let modes = StudyMode::all();
    match key {
        KeyCode::Char('j') | KeyCode::Down => {
            if state.cursor + 1 < modes.len() {
                state.cursor += 1;
            }
        }
        KeyCode::Char('k') | KeyCode::Up => {
            if state.cursor > 0 {
                state.cursor -= 1;
            }
        }
        KeyCode::Enter => {
            state.mode = modes[state.cursor].clone();
            state.cursor = 0;
            state.screen = Screen::Study;
        }
        KeyCode::Esc => {
            state.cursor = 0;
            state.screen = Screen::LevelSelect;
        }
        _ => {}
    }
}

fn handle_study(state: &mut AppState, key: KeyCode) {
    match key {
        KeyCode::Char(c) => {
            state.input.push(c);
        }
        KeyCode::Backspace => {
            state.input.pop();
        }
        KeyCode::Enter => {
            let correct = state.check_answer();
            state.last_grade = Some(if correct { 4 } else { 1 });
            state.show_answer = true;
            state.screen = Screen::Grade;
        }
        KeyCode::Esc => {
            state.last_grade = Some(0);
            state.show_answer = true;
            state.screen = Screen::Grade;
        }
        _ => {}
    }
}

fn handle_grade(state: &mut AppState, key: KeyCode, conn: &rusqlite::Connection) -> Result<()> {
    match key {
        KeyCode::Char('h') | KeyCode::Left => {
            if let Some(g) = state.last_grade {
                state.last_grade = Some(g.saturating_sub(1));
            }
        }
        KeyCode::Char('l') | KeyCode::Right => {
            if let Some(g) = state.last_grade {
                state.last_grade = Some((g + 1).min(5));
            }
        }
        KeyCode::Char(c) if ('0'..='5').contains(&c) => {
            state.last_grade = Some(c as u8 - b'0');
        }
        KeyCode::Enter => {
            let grade = state.last_grade.unwrap_or(0);

            if let Some(card) = state.current_card() {
                let result = sm2::calculate(
                    grade,
                    card.progress.ease_factor,
                    card.progress.interval,
                    card.progress.repetitions,
                );

                db::update_card(
                    conn,
                    card.word.id,
                    result.ease_factor,
                    result.interval,
                    result.repetitions,
                )?;

                if grade >= 3 {
                    state.session_correct += 1;
                }
                state.session_total += 1;
            }

            state.next_card();

            if state.is_session_done() {
                state.screen = Screen::Menu;
            } else {
                state.screen = Screen::Study;
            }
        }
        KeyCode::Esc => {
            state.screen = Screen::Menu;
        }
        _ => {}
    }

    Ok(())
}

fn handle_stats(state: &mut AppState, key: KeyCode) {
    match key {
        KeyCode::Esc | KeyCode::Char('q') => {
            state.cursor = 0;
            state.screen = Screen::Menu;
        }
        _ => {}
    }
}
