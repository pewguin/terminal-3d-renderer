mod rendering;
mod geometry;
mod math;
mod debug;
mod interface;

use glam::Vec3;
use termion::{async_stdin, raw::IntoRawMode, terminal_size};
use std::io::{Write, stdout};
use std::{backtrace, panic};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use termion::event::Key;
use termion::input::TermRead;
use crate::debug::debug_logger::{get_logs, log_disp};
use crate::interface::parsing::command_parser::CommandKind;
use crate::interface::parsing::mesh_parser::parse_mesh;
use crate::rendering::renderer::Renderer;
use crate::interface::input::Input;
use crate::rendering::object::Object;

const FRAME_TIME: f32 = 1.0 / 60.0;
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

    let size = 40.0;

    let cube_mesh = match parse_mesh(&Path::new("assets/torus.obj")) {
        Ok(mesh) => mesh,
        Err(e) => panic!("{}", e)
    };

    let mut cube = Object::new(cube_mesh);
    cube.transform.scale = Vec3::splat(size);
    cube.transform.translation = Vec3::Z * 100.0;
    renderer.add_object(cube);

    let mut selected = 0;
    
    'frame: loop {
        while let Some(Ok(key)) = stdin.next() {
            if key == Key::Char('q') {
                break 'frame;
            }
            if let Some(cmd) = input.process_key(key) {
                match cmd {
                    Ok(c) => match c.1 {
                        CommandKind::Transform(t) => renderer.add_command(c.0.unwrap_or(selected) as usize, t),
                        CommandKind::Open(p) => {
                            match parse_mesh(p.as_path()) {
                                Ok(mesh) => {
                                    renderer.add_object(Object::new(mesh))
                                },
                                Err(e) => log_disp(2, e)
                            }
                        },
                        CommandKind::Select => {
                            match c.0 {
                                Some(i) => selected = i,
                                None => log_disp(2, "specify object to select")
                            }
                        },
                    },
                    Err(e) => log_disp(2, e),
                }
            }
        }

        renderer.update(FRAME_TIME);

        log_disp(1, &input);

        renderer.render();
        renderer.add_lines(get_logs(term_dims.1));

        renderer.show(&mut stdout);

        sleep(Duration::from_secs_f32(FRAME_TIME));
    }

    write!(stdout, "{}{}", termion::cursor::Show, termion::screen::ToMainScreen).unwrap();
}
