use rand::{RngExt, SeedableRng};
use ratatui::widgets::canvas::{Canvas, Points};
use ratatui::{self, Frame, layout::Rect};
use ratatui::symbols::{Marker};
use rand::rngs::StdRng;
use ratatui::style::Color;

const SEED: u64 = 7;
const INVALID: usize = usize::MAX;

pub fn render_sim(frame: &mut Frame, area: Rect, cells: &mut Option<Vec<Cell>>){
    let width = u32::from(area.width);
    let height = u32::from(area.height);
    
    let width_f = f64::from(area.width);
    let height_f = f64::from(area.height);

    let cells = cells.get_or_insert_with(||{init_cells(SEED, width, height)}); 

    if cells.len() >= (width * height) as usize {
        cells.truncate((width * height) as usize);

    }

    for cell in cells.iter_mut() {
        cell.toggle();
    }

    for i in 0..cells.len() {
        Cell::test_surround(cells, width, i);
    }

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
        if rng.random_bool(0.2) {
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
        }
    }

    pub fn test_surround(cells: &mut [Cell], width: u32, i: usize){
        let mut count = 0;
        let cell_len = cells.len();
        let w = width as usize;

        let blc  = i == 0;
        let brc  = w - 1 == i;
        let tlc = (cell_len - w) == i;
        let trc = cell_len - 1 == i;

        let te = i >= cell_len - w;
        let be = i < w;
        let re = i % w == w - 1;
        let le =  i % w == 0;

        
        let mut neighbors = [INVALID; 8];

        match () {
            _ if blc => {
                neighbors[1] = i + 1;
                neighbors[3] = i + w;
                neighbors[7] = i + w + 1;
            },
            _ if brc => {
                neighbors[0] = i - 1;
                neighbors[3] = i + w;
                neighbors[5] = i + w - 1;
            },
            _ if tlc => {
                neighbors[1] = i + 1;
                neighbors[2] = i - w;
                neighbors[6] = i - w + 1;
            },
            _ if trc => {
                neighbors[0] = i - 1;
                neighbors[2] = i - w;
                neighbors[4] = i - w - 1;
            },

            _ if te => {
                neighbors[0] = i - 1;
                neighbors[1] = i + 1;
                neighbors[2] = i - w;
                neighbors[4] = i - w - 1;
                neighbors[6] = i - w + 1;
            },
            _ if be => {
                neighbors[0] = i - 1;
                neighbors[1] = i + 1;
                neighbors[3] = i + w;
                neighbors[5] = i + w - 1;
                neighbors[7] = i + w + 1;
            },
            _ if re => {
                neighbors[0] = i - 1;
                neighbors[2] = i - w;
                neighbors[3] = i + w;
                neighbors[4] = i - w - 1;
                neighbors[5] = i + w - 1;
            },
            _ if le => {
                neighbors[1] = i + 1;
                neighbors[2] = i - w;
                neighbors[3] = i + w;
                neighbors[6] = i - w + 1;
                neighbors[7] = i + w + 1;
            },

            _ => {
                neighbors[0] = i - 1;
                neighbors[1] = i + 1;
                neighbors[2] = i - w;
                neighbors[3] = i + w;
                neighbors[4] = i - w - 1;
                neighbors[5] = i + w - 1;
                neighbors[6] = i - w + 1;
                neighbors[7] = i + w + 1;
            }
        } 

        for n in neighbors {
            if n != INVALID && cells[n].alive {
                count += 1;
            }
        }

        if ((count < 2) | (count > 3)) & (cells[i].alive) {
            cells[i].switch = true; // Kill
        } else if (count == 3) & (!cells[i].alive) {
            cells[i].switch = true; // Revive
        }
    }
}
