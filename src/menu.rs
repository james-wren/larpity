use ratatui::{self, DefaultTerminal};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::Frame;
use ratatui::text::{Line, Span};
use ratatui::style::{Color, Modifier, Stylize};
use ratatui::widgets::{Block, List, ListState};

use crate::game_of_life;

pub fn render_menu(frame: &mut Frame, list_state: &mut ListState) {
    let vertical = Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);

    let title = Line::from_iter([
        Span::from("Larpity").bold(),
        Span::from(" (press 'q' to quit)"),
    ]);

    frame.render_widget(title.centered(), top);

    render_body_block(frame, main, list_state);
}

fn render_body_block(frame: &mut Frame, area: Rect, list_state: &mut ListState){
    let block = Block::bordered().title("Select an application");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    render_app_list(frame, inner, list_state);
}


fn render_app_list(frame: &mut Frame, area: Rect, list_state: &mut ListState){
    let items = ["Game of Life", "Zacharey"];
    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("-> ");

    frame.render_stateful_widget(list, area, list_state);
}

pub fn select_page(terminal: &mut DefaultTerminal, i: Option<i32>) -> std::io::Result<()> {
    match i {
        Some(0) => game_of_life::start(terminal),
        _ => Ok(()),
    }
}