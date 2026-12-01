use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::Block;
use ratatui::style::Stylize;
use ratatui::{DefaultTerminal, Frame};
use ratatui;

mod game;

pub fn start(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(|frame|{
            render_sim(frame);
        })?;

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

fn render_sim(frame: &mut Frame) {
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);

    let title = Line::from("Conway's Game Of Life").bold().centered();
    
    frame.render_widget(title, top);

    render_game_body(frame, main);
}

fn render_game_body(frame: &mut Frame, area: Rect) {
    let block = Block::bordered();

    let inner = block.inner(area);
    frame.render_widget(block, area);

    game::render_sim(frame, inner);
}