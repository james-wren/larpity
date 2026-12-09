mod menu;
mod settings;
pub mod game_of_life;
use ratatui::{DefaultTerminal, crossterm::{event::{self, Event, KeyCode, KeyEventKind}}, widgets::ListState};
use crate::{menu::select_page, settings::SETTINGS};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(larpity)?;
    Ok(())
}

fn larpity(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut list_state = ListState::default().with_selected(Some(0));

    loop {
        terminal.draw(|frame|{
            menu::render_page(frame, &mut list_state, 0);
        })?;
    
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') => break Ok(()),
                KeyCode::Up => list_state.select_previous(),
                KeyCode::Down => list_state.select_next(),
                KeyCode::Enter => select_page(terminal ,list_state.selected().and_then(|n| i32::try_from(n).ok()))?,
                KeyCode::Right => settings_menu(terminal, list_state.selected().unwrap_or(usize::MAX))?,
                _ => {}
            }
        }
    }
}

fn settings_menu(terminal: &mut DefaultTerminal, i: usize) -> std::io::Result<()> {
    let mut list_state = ListState::default().with_selected(Some(0));

    match i {
        0 => {
            loop {
                terminal.draw(|frame|{
                    menu::render_page(frame, &mut list_state, 1);
                })?;
            
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
    
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Enter => break,
                        KeyCode::Up => list_state.select_previous(),
                        KeyCode::Down => list_state.select_next(),
                        KeyCode::Left => {
                            let mut settings = SETTINGS.lock().unwrap();
                            let s = &mut settings[list_state.selected().unwrap_or(0)];

                            s.selected = (s.selected + s.options.len() - 1) % s.options.len();
                        },
                        KeyCode::Right => {
                            let mut settings = SETTINGS.lock().unwrap();
                            let s = &mut settings[list_state.selected().unwrap_or(0)];

                            s.selected = (s.selected + 1) % s.options.len();
                        },
                        _ => {}
                    }
                }
            }
        },
        _ => {}
    }
    Ok(())
}