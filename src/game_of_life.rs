use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Block;
use ratatui::style::Stylize;
use ratatui::{DefaultTerminal, Frame};
use ratatui;

mod game;

pub fn start(terminal: &mut DefaultTerminal, color: usize, seed: u64) -> std::io::Result<()> {
    let mut cells: Option<Vec<game::Cell>> = None;

    loop {
        terminal.draw(|frame|{
            render_sim(frame, &mut cells, color, seed);
        })?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                if key.code == KeyCode::Char('q') {
                    break Ok(());
                }
            }
        }
    }
}

fn render_sim(frame: &mut Frame, cells: &mut Option<Vec<game::Cell>>, color: usize, seed: u64) {
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);

    let title = Line::from("Conway's game of life").bold().centered();
    
    frame.render_widget(title, top);

    render_game_body(frame, main, cells, color, seed);
}

fn render_game_body(frame: &mut Frame, area: Rect, cells: &mut Option<Vec<game::Cell>>, color: usize, seed: u64) {
    let block = Block::bordered();

    let inner = block.inner(area);
    frame.render_widget(block, area);

    game::render_sim(frame, inner, cells, color, seed);
}