use ratatui::{DefaultTerminal, Frame, crossterm::{self}};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(larpity)?;
    Ok(())
}

fn larpity(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    loop {
        terminal.draw(render)?;
        if crossterm::event::read()?.is_key_press() {
            break Ok(());
        }
    }
}

fn render(frame: &mut Frame) {
    frame.render_widget("Larpity", frame.area());
}