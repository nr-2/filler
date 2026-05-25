use sdl2::event::Event;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;
use sdl2::EventPump;

use crate::board::Board;
use crate::player::Player;

const CELL: u32 = 18;

pub struct Visualizer {
    canvas: Canvas<Window>,
    event_pump: EventPump,
}

impl Visualizer {
    pub fn new(width: usize, height: usize) -> Self {
        let sdl = sdl2::init().unwrap();
        let video = sdl.video().unwrap();
        let event_pump = sdl.event_pump().unwrap();

        let window = video
            .window("Filler", width as u32 * CELL, height as u32 * CELL)
            .position_centered()
            .build()
            .unwrap();

        let canvas = window.into_canvas().build().unwrap();

        Self { canvas, event_pump }
    }

    pub fn render(&mut self, board: &Board, me: &Player, opponent: &Player) {
        for event in self.event_pump.poll_iter() {
            if let Event::Quit { .. } = event {
                std::process::exit(0);
            }
        }

        self.canvas.set_draw_color(Color::RGB(20, 20, 20));
        self.canvas.clear();

        for y in 0..board.height {
            for x in 0..board.width {
                let color = cell_color(board.cell(x, y), me, opponent);
                self.canvas.set_draw_color(color);
                self.canvas
                    .fill_rect(Rect::new(
                        (x as u32 * CELL) as i32,
                        (y as u32 * CELL) as i32,
                        CELL - 1,
                        CELL - 1,
                    ))
                    .unwrap();
            }
        }

        self.canvas.present();
    }

    pub fn wait_until_closed(&mut self) {
        loop {
            for event in self.event_pump.wait_iter() {
                if let Event::Quit { .. } = event {
                    return;
                }
            }
        }
    }
}

fn cell_color(c: char, me: &Player, opponent: &Player) -> Color {
    if c == me.territory {
        Color::RGB(50, 100, 200)
    } else if c == me.last_placed {
        Color::RGB(120, 190, 255)
    } else if c == opponent.territory {
        Color::RGB(200, 50, 50)
    } else if c == opponent.last_placed {
        Color::RGB(255, 110, 110)
    } else {
        Color::RGB(40, 40, 40)
    }
}