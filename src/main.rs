mod rendering;
mod geometry;
mod math;
mod debug;
mod interface;
mod parser;

use termion::{async_stdin, raw::IntoRawMode, terminal_size};
use std::io::{Write, stdout};
use std::{backtrace, panic};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use termion::event::Key;
use termion::input::TermRead;
use crate::debug::debug_logger::{get_logs, log, log_disp};
use crate::math::vertex::Vertex;
use crate::rendering::renderer::Renderer;
use crate::interface::input::Input;
use crate::interface::parser::parse_mesh;
use crate::rendering::object::Object;

const FRAME_TIME: Duration = Duration::from_micros(16_667);
fn main() {
    let mut stdout = stdout().into_raw_mode().expect("failed to convert terminal to raw mode");
    let mut stdin = async_stdin().keys();

    panic::set_hook(Box::new(|panic_info| {
        write!(std::io::stdout(), "{}{}", termion::screen::ToMainScreen, termion::cursor::Show).unwrap();
        println!("{}", panic_info);
        println!("{}", backtrace::Backtrace::force_capture());
    }));

    write!(stdout, "{}{}", termion::cursor::Hide, termion::screen::ToAlternateScreen).unwrap();

    let term_dims = terminal_size().expect("failed to obtain terminal dimensions");

    let mut renderer = Renderer::new(term_dims.0, term_dims.1);
    renderer.clear_buffer();
    let mut input = Input::new();

    let size = 20.0;

    let cube_mesh = match parse_mesh(&Path::new("assets/torus.obj")) {
        Ok(mesh) => mesh,
        Err(e) => panic!("{}", e)
    };
    let cube = Object::new(cube_mesh * size);
    renderer.add_object(cube);
    
    'frame: loop {
        while let Some(Ok(key)) = stdin.next() {
            if key == Key::Char('q') {
                break 'frame;
            }
            if let Some(cmd) = input.process_key(key) {
                renderer.add_command(0, cmd);
            }
        }

        renderer.update(FRAME_TIME);

        log_disp(1, &input);
        let vert = Vertex::new(1.0, 1.0, 4.0);
        log(5, format!("{:?} projects onto {:?}", vert, renderer.camera.project(vert)));

        renderer.render();
        renderer.add_lines(get_logs(term_dims.1));

        renderer.show(&mut stdout);

        sleep(FRAME_TIME);
    }

    write!(stdout, "{}{}", termion::cursor::Show, termion::screen::ToMainScreen).unwrap();
}
