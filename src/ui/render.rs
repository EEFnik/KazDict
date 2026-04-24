use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Gauge, List, ListItem, Paragraph},
};

use crate::ui::app_state::{AppState, MenuItem, Screen, StudyMode};

pub fn draw(frame: &mut Frame, state: &AppState) {
    match state.screen {
        Screen::Menu => draw_menu(frame, state),
        Screen::LevelSelect => draw_level_select(frame, state),
        Screen::ModeSelect => draw_mode_select(frame, state),
        Screen::Study => draw_study(frame, state),
        Screen::Grade => draw_grade(frame, state),
        Screen::Stats => draw_stats(frame, state),
        Screen::Quit => {}
    }
}

fn base_block(title: &str) -> Block {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(format!(" {} ", title))
        .title_alignment(Alignment::Center)
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(layout[1])[1]
}

fn draw_menu(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(40, 50, frame.area());
    frame.render_widget(Clear, area);

    let items: Vec<ListItem> = MenuItem::all()
        .iter()
        .enumerate()
        .map(|(i, item)| {
            let style = if i == state.cursor {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            ListItem::new(Line::from(Span::styled(
                format!("  {}  ", item.label()),
                style,
            )))
        })
        .collect();

    let list = List::new(items)
        .block(base_block("KazDict"))
        .highlight_style(Style::default().fg(Color::Yellow));

    frame.render_widget(list, area);
}

fn draw_level_select(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(40, 60, frame.area());
    frame.render_widget(Clear, area);

    let items: Vec<ListItem> = (1u8..=6)
        .map(|lvl| {
            let selected = state.levels.contains(&lvl);
            let marker = if selected { "●" } else { "○" };
            let style = if selected {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            ListItem::new(Line::from(Span::styled(
                format!("  {} Level {}  ", marker, lvl),
                style,
            )))
        })
        .collect();

    let hint = Paragraph::new("1-6 toggle  a all  n none  Enter confirm  Esc back")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let list = List::new(items).block(base_block("Select Levels"));
    frame.render_widget(list, chunks[0]);
    frame.render_widget(hint, chunks[1]);
}

fn draw_mode_select(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(44, 55, frame.area());
    frame.render_widget(Clear, area);

    let items: Vec<ListItem> = StudyMode::all()
        .iter()
        .enumerate()
        .map(|(i, mode)| {
            let style = if i == state.cursor {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Gray)
            };
            ListItem::new(Line::from(Span::styled(
                format!("  {}  ", mode.label()),
                style,
            )))
        })
        .collect();

    let list = List::new(items).block(base_block("Study Mode"));
    frame.render_widget(list, area);
}

fn draw_study(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(60, 60, frame.area());
    frame.render_widget(Clear, area);

    let card = match state.current_card() {
        Some(c) => c,
        None => return,
    };

    let progress_text = format!("{} / {}", state.current + 1, state.queue.len());

    let prompt = state.mode.prompt(card);
    let mode_lbl = state.mode.label();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(5),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    let top = Paragraph::new(Line::from(vec![
        Span::styled(mode_lbl, Style::default().fg(Color::DarkGray)),
        Span::raw("  "),
        Span::styled(progress_text, Style::default().fg(Color::DarkGray)),
    ]))
    .alignment(Alignment::Center)
    .block(Block::default().borders(Borders::NONE));
    frame.render_widget(top, chunks[0]);

    let prompt_widget = Paragraph::new(prompt)
        .style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(base_block(""));
    frame.render_widget(prompt_widget, chunks[1]);

    let input_widget = Paragraph::new(state.input.as_str())
        .style(Style::default().fg(Color::Yellow))
        .block(base_block("Answer"));
    frame.render_widget(input_widget, chunks[2]);

    let hint = Paragraph::new("Enter submit  Esc skip")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(hint, chunks[3]);
}

fn draw_grade(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(60, 70, frame.area());
    frame.render_widget(Clear, area);

    let card = match state.current_card() {
        Some(c) => c,
        None => return,
    };

    let correct = state.check_answer();
    let answer = state.mode.answer(card);
    let hint = state.mode.hint(card);
    let grade = state.last_grade.unwrap_or(0);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(2),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(area);

    let (result_text, result_color) = if correct {
        ("✓ Correct", Color::Green)
    } else {
        ("✗ Wrong", Color::Red)
    };
    let result_widget = Paragraph::new(result_text)
        .style(
            Style::default()
                .fg(result_color)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(result_widget, chunks[0]);

    let answer_widget = Paragraph::new(format!("→ {}", answer))
        .style(Style::default().fg(Color::White))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(answer_widget, chunks[1]);

    if let Some(h) = hint {
        let hint_widget = Paragraph::new(format!("[{}]", h))
            .style(Style::default().fg(Color::DarkGray))
            .alignment(Alignment::Center);
        frame.render_widget(hint_widget, chunks[2]);
    }

    let grade_labels = [
        "0 Blackout",
        "1 Wrong",
        "2 Hard",
        "3 Okay",
        "4 Good",
        "5 Perfect",
    ];
    let grade_spans: Vec<Span> = grade_labels
        .iter()
        .enumerate()
        .flat_map(|(i, label)| {
            let style = if i == grade as usize {
                Style::default()
                    .fg(Color::Black)
                    .bg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            vec![Span::styled(format!(" {} ", label), style), Span::raw(" ")]
        })
        .collect();

    let grade_widget = Paragraph::new(Line::from(grade_spans))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::NONE));
    frame.render_widget(grade_widget, chunks[3]);

    let keys = Paragraph::new("← → adjust  0-5 jump  Enter confirm  Esc menu")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(keys, chunks[4]);
}

fn draw_stats(frame: &mut Frame, state: &AppState) {
    let area = centered_rect(50, 70, frame.area());
    frame.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)])
        .split(area);

    let bars: Vec<ListItem> = (1u8..=6)
        .map(|lvl| {
            ListItem::new(Line::from(Span::styled(
                format!("  Level {}  ", lvl),
                Style::default().fg(Color::Gray),
            )))
        })
        .collect();

    let list = List::new(bars).block(base_block("Stats"));
    frame.render_widget(list, chunks[0]);

    let hint = Paragraph::new("Esc / q  back")
        .style(Style::default().fg(Color::DarkGray))
        .alignment(Alignment::Center);
    frame.render_widget(hint, chunks[1]);
}
