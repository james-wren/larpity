use ratatui::{self, DefaultTerminal};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::Frame;
use ratatui::style::{Color, Modifier};
use ratatui::widgets::{Block, List, ListState, Paragraph};

const TITLE: &str = r#"
                                                            ______                                                           
 _____                _____        ___________        _____|\     \   ____________    ________    ________   ______   _____  
|\    \             /      |_      \          \      /     / |     | /            \  /        \  /        \ |\     \ |     | 
 \\    \           /         \      \    /\    \    |      |/     /||\___/\  \\___/||\         \/         /|\ \     \|     | 
  \\    \         |     /\    \      |   \_\    |   |      |\____/ | \|____\  \___|/| \            /\____/ | \ \           | 
   \|    | ______ |    |  |    \     |      ___/    |\     \    | /        |  |     |  \______/\   \     | |  \ \____      | 
    |    |/      \|     \/      \    |      \  ____ | \     \___|/    __  /   / __   \ |      | \   \____|/    \|___/     /| 
    /            ||\      /\     \  /     /\ \/    \|  \     \       /  \/   /_/  |   \|______|  \   \             /     / | 
   /_____/\_____/|| \_____\ \_____\/_____/ |\______| \  \_____\     |____________/|            \  \___\           /_____/  / 
  |      | |    ||| |     | |     ||     | | |     |  \ |     |     |           | /             \ |   |           |     | / 
  |______|/|____|/ \|_____|\|_____||_____|/ \|_____|   \|_____|     |___________|/               \|___|           |_____|/   


                            A TUI screen saver collection to help make your computer look cooler than it is.                         
                                            ('q' to quit, arrow keys to navigate)                                                
"#;

use crate::game_of_life;

pub fn render_menu(frame: &mut Frame, list_state: &mut ListState) {
    let vertical = Layout::vertical([Constraint::Length(16), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);

    let title = Paragraph::new(TITLE);

    frame.render_widget(title.centered(), top);

    render_body_block(frame, main, list_state);
}

fn render_body_block(frame: &mut Frame, area: Rect, list_state: &mut ListState){
    let block = Block::bordered().title("Select an application (enter to select, right arrow to modify settings)");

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

pub fn select_page(terminal: &mut DefaultTerminal, i: Option<i32>, settings: &Vec<SettOptions>) -> std::io::Result<()> {
    match i {
        Some(0) => game_of_life::start(terminal, settings[0].selected, settings[1].selected as u64),
        _ => Ok(()),
    }
}

#[derive(Clone)]
pub struct SettOptions {
    pub name: String,
    pub options: Vec<String>,
    pub selected: usize,
}

pub fn render_settings(frame: &mut Frame, settings: Vec<SettOptions>, list_state: &mut ListState){
    let vertical = Layout::vertical([Constraint::Length(16), Constraint::Fill(1)]).spacing(1);
    let [top, main] = frame.area().layout(&vertical);

    let title = Paragraph::new(TITLE);

    frame.render_widget(title.centered(), top);

    render_settings_body(frame, main,settings, list_state);
}

fn render_settings_body(frame: &mut Frame, area: Rect, settings: Vec<SettOptions>, list_state: &mut ListState){
    let block = Block::bordered().title("Modify settings (<-/-> to change a setting, enter to confirm settings)");

    let inner = block.inner(area);
    frame.render_widget(block, area);

    render_settings_list(frame, inner, settings,  list_state);
}

fn render_settings_list(frame: &mut Frame, area: Rect, settings: Vec<SettOptions>, list_state: &mut ListState){
    let mut items:Vec<String>   = Vec::with_capacity(settings.len());
    for s in &settings {
        let selected = &s.options[s.selected];

        let padding = (area.width as usize).saturating_sub(
            selected.len() + s.name.len() + 17
        );

        items.push(format!("{}{}{}{}{}", s.name, " ".repeat(padding), "< ",selected, " >"));
    }

    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("-> ");

    frame.render_stateful_widget(list, area, list_state);
}