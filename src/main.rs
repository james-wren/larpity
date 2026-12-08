mod menu;
pub mod game_of_life;
use ratatui::{DefaultTerminal, crossterm::{event::{self, Event, KeyCode, KeyEventKind}}, widgets::ListState};
use crate::menu::{SettOptions, select_page};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(larpity)?;
    Ok(())
}

fn larpity(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut list_state = ListState::default().with_selected(Some(0));

    let mut settings = [
            menu::SettOptions {
                name: String::from("Color Theme"),
                options: [
                    String::from("Original"),
                    String::from("Moss"),
                    String::from("Slime Mold"),
                    String::from("Lava"),
                    String::from("Water")
                ].to_vec(),
                selected: 0,
            },
            menu::SettOptions {
                name: String::from("Seed"),
                options: (0..=1000).map(|n| n.to_string()).collect(),
                selected: 0
            }
        ].to_vec();

    loop {
        terminal.draw(|frame|{
            menu::render_menu(frame, &mut list_state);
        })?;
    
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            match key.code {
                KeyCode::Char('q') => break Ok(()),
                KeyCode::Up => list_state.select_previous(),
                KeyCode::Down => list_state.select_next(),
                KeyCode::Enter => select_page(terminal ,list_state.selected().and_then(|n| i32::try_from(n).ok()), &settings)?,
                KeyCode::Right => settings_menu(terminal, list_state.selected().unwrap_or(usize::MAX), &mut settings)?,
                _ => {}
            }
        }
    }
}

fn settings_menu(terminal: &mut DefaultTerminal, i: usize, settings: &mut Vec<SettOptions>) -> std::io::Result<()> {
    let mut list_state = ListState::default().with_selected(Some(0));
    
    match i {
        0 => {
            loop {
                terminal.draw(|frame|{
                    menu::render_settings(frame, settings.clone(), &mut list_state);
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
                            let s = &mut settings[list_state.selected().unwrap_or(0)];

                            s.selected = (s.selected + s.options.len() - 1) % s.options.len();
                        },
                        KeyCode::Right => {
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