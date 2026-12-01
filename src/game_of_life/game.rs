use ratatui::widgets::canvas::{Canvas, Line};
use ratatui::{self, Frame, layout::Rect};
use ratatui::symbols::Marker;
use ratatui::style::Color;


pub fn render_sim(frame: &mut Frame, area: Rect){
    let width = usize::from(area.width);
    let height = usize::from(area.height);
    
    let width_f = f64::from(area.width);
    let height_f = f64::from(area.height);

    let canvas = Canvas::default()
        .x_bounds([0.0, width_f])
        .y_bounds([0.0, height_f])
        .marker(Marker::Block)
        .paint(|ctx| {
            
        });

        frame.render_widget(canvas, area);
}

fn init_cells(seed: usize, width: usize, height: usize) -> Vec<Cell>{
    let mut cells = Vec::new();

    for y in 0..width {
        for x in 0..height{
            cells.push(Cell {
                x,
                y,
                alive: false,
                switch: false,
            });
        }
    }

    return cells
}

#[derive(Clone, Copy)]
struct Cell {
    pub x: usize,
    pub y: usize,
    pub alive: bool,
    pub switch: bool,
}

impl Cell {
    pub fn new(x: usize, y: usize) -> Self {
        Self {
            x,
            y,
            alive: false,
            switch: false,
        }
    }

    pub fn toggle(&mut self) {
        if self.switch {
            self.alive = !self.alive;
            self.switch = false;
        } else {
            self.switch = true;
        }
    }
}
