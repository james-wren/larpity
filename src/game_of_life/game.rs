use rand::{RngExt, SeedableRng};
use ratatui::widgets::canvas::{Canvas, Points};
use ratatui::{self, Frame, layout::Rect};
use ratatui::symbols::{Marker};
use rand::rngs::StdRng;
use ratatui::style::Color;

const SEED: u64 = 7678873464738273839;

pub fn render_sim(frame: &mut Frame, area: Rect, cells: &mut Option<Vec<Cell>>){
    let width = u32::from(area.width);
    let height = u32::from(area.height);
    
    let width_f = f64::from(area.width);
    let height_f = f64::from(area.height);

    let cells = cells.get_or_insert_with(||{init_cells(SEED, width, height)}); 

    let canvas = Canvas::default()
        .x_bounds([0.0, width_f])
        .y_bounds([0.0, height_f])
        .marker(Marker::Block)
        .paint(|ctx| {
            for cell in cells.iter() {
                if cell.alive {
                    ctx.draw(&Points{
                        coords: &[(f64::from(cell.x), f64::from(cell.y))],
                        color: Color::White,
                    });
                }
            }
        });

        frame.render_widget(canvas, area);
}

pub fn init_cells(seed: u64, width: u32, height: u32) -> Vec<Cell>{
    let mut cells = Vec::new();

    for y in 0..height {
        for x in 0..width{
            cells.push(Cell::new(x, y));
        }
    }

    let mut rng = StdRng::seed_from_u64(seed);

    for i in 0..cells.len() {
        if rng.random_bool(0.3) {
            cells[i].alive = true;
        }
    } 
    return cells
}

#[derive(Clone, Copy)]
pub struct Cell {
    pub x: u32,
    pub y: u32,
    pub alive: bool,
    pub switch: bool,
}

impl Cell {
    pub fn new(x: u32, y: u32) -> Self {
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

    pub fn check(cells: Vec<Cell>){

    }
}
