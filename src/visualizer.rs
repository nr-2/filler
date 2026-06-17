use sdl2::EventPump;
use sdl2::event::Event;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::board::Board;
use crate::player::Player;

pub struct Visualizer {
    canvas: Canvas<Window>,
    event_pump: EventPump,
    cell_size: u32,
}

impl Visualizer {
    pub fn new(width: usize, height: usize) -> Self {
        let cell_size = 8;
        let sdl = sdl2::init().expect("failed to initialize SDL2");
        let video = sdl.video().expect("failed to initialize SDL2 video");
        let window = video
            .window(
                "Filler Visualizer",
                width as u32 * cell_size,
                height as u32 * cell_size,
            )
            .position_centered()
            .build()
            .expect("failed to create visualizer window");
        let canvas = window
            .into_canvas()
            .present_vsync()
            .build()
            .expect("failed to create visualizer canvas");
        let event_pump = sdl.event_pump().expect("failed to create SDL2 event pump");

        Self {
            canvas,
            event_pump,
            cell_size,
        }
    }

    pub fn render(&mut self, board: &Board, me: &Player, opponent: &Player) {
        self.handle_events();
        self.canvas.set_draw_color(Color::RGB(20, 20, 20));
        self.canvas.clear();

        for y in 0..board.height {
            for x in 0..board.width {
                let color = cell_color(board.grid[y][x], me, opponent);
                self.canvas.set_draw_color(color);
                let rect = Rect::new(
                    x as i32 * self.cell_size as i32,
                    y as i32 * self.cell_size as i32,
                    self.cell_size,
                    self.cell_size,
                );
                let _ = self.canvas.fill_rect(rect);
            }
        }

        self.canvas.present();
    }

    pub fn wait_until_closed(&mut self) {
        loop {
            for event in self.event_pump.poll_iter() {
                if matches!(event, Event::Quit { .. }) {
                    return;
                }
            }
        }
    }

    fn handle_events(&mut self) {
        for event in self.event_pump.poll_iter() {
            if matches!(event, Event::Quit { .. }) {
                std::process::exit(0);
            }
        }
    }
}

fn cell_color(c: char, me: &Player, opponent: &Player) -> Color {
    if me.owns(c) {
        Color::RGB(70, 180, 255)
    } else if opponent.owns(c) {
        Color::RGB(255, 90, 110)
    } else {
        Color::RGB(35, 35, 35)
    }
}
