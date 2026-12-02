mod menu;
pub mod game_of_life;
use ratatui::{DefaultTerminal, crossterm::{event::{self, Event, KeyCode, KeyEventKind}}, widgets::ListState};
use crate::menu::select_page;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(larpity)?;
    Ok(())
}

fn larpity(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut list_state = ListState::default().with_selected(Some(0));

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
                KeyCode::Enter => select_page(terminal ,list_state.selected().and_then(|n| i32::try_from(n).ok()))?,
                _ => {}
            }
        }
    }
}