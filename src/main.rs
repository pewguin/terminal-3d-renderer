mod rendering;
mod geometry;
mod math;
mod debug;
mod interface;
mod parser;

use std::cmp::Ordering;
use termion::{async_stdin, raw::IntoRawMode, terminal_size};
use std::io::{Write, stdin, stdout, Read};
use std::{backtrace, panic};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;
use termion::event::Key;
use termion::input::TermRead;
use rendering::screen_buffer::ScreenBuffer;
use crate::debug::debug_logger::{get_logs, log, log_disp};
use crate::interface::move_mode::MoveMode;
use crate::rendering::renderer::Renderer;
use math::euler_rotation::EulerRotation;
use math::triangle::Triangle;
use math::vector::Vector;
use math::vertex::Vertex;
use rendering::camera::Camera;
use math::mesh::Mesh;
use crate::interface::input::Input;
use crate::interface::parser::parse_mesh;
use crate::math::projection_type::ProjectionType;
use crate::rendering::object::Object;
use crate::rendering::point::Point;

const FRAME_TIME: Duration = Duration::from_micros(16_667);
fn main() {
    let mut stdout = stdout().into_raw_mode().expect("failed to convert terminal to raw mode");
    let mut stdin = async_stdin().keys();

    panic::set_hook(Box::new(|panic_info| {
        write!(std::io::stdout(), "{}{}", termion::screen::ToMainScreen, termion::cursor::Show).unwrap();
        eprintln!("{}", panic_info);
        eprintln!("{}", backtrace::Backtrace::force_capture());
    }));

    write!(stdout, "{}{}", termion::cursor::Hide, termion::screen::ToAlternateScreen).unwrap();

    let term_dims = terminal_size().expect("failed to obtain terminal dimensions");

    let mut renderer = Renderer::new(term_dims.0, term_dims.1);
    renderer.clear_buffer();
    let mut input = Input::new();

    let size = 20.0;
    let mut time = 0.0;
    let mut rot = 0.1;
    let mut pos = 1.0;
    let mut prj_type = ProjectionType::Perspective;
    let mut mv_mode = MoveMode::Rotation;

    let tetrahedron_mesh = match parse_mesh(&Path::new("assets/tetrahedron.obj")) {
        Ok(mesh) => mesh,
        Err(e) => panic!("{}", e)
    };
    let tetrahedron = Object::new(tetrahedron_mesh * size);
    // render_buffer.add_mesh_worldspace(tetrahedron, &cam);

    let cube_mesh = match parse_mesh(&Path::new("assets/torus.obj")) {
        Ok(mesh) => mesh,
        Err(e) => panic!("{}", e)
    };
    let cube = Object::new(cube_mesh * size);
    renderer.add_object(cube);

    // let red = Stroke::new([255, 0, 0], '█');
    // let blue = Stroke::new([0, 0, 255], '█');
    // let t = Triangle::from_vertexes(
    //     Vertex::new(-1.0, -1.0, 0.0),
    //     Vertex::new(1.0, -1.0, 0.0),
    //     Vertex::new(0.0, 1.0, 0.0),
    //     red
    // ) * 10.0;
    // let m = Mesh::new([t + Vector::new(10.0, 0.0, 0.0), t.with_stroke(blue) + Vector::new(-10.0, 0.0, 0.0)].to_vec());
    // let o = Object::new(m);
    // renderer.add_object(o);
    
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
        log(2, &prj_type);
        log(3, &mv_mode);
        log(5, "hello!!!! is anyone there");

        renderer.render();
        renderer.add_lines(get_logs(term_dims.1));

        // for l in get_logs(screen_buffer.height) {
        //     screen_buffer.fill_string(l.1.as_str(), Point::new(1.0, l.0 as f32 - 1.0));
        // }
        // screen_buffer.write(&mut stdout);
        // screen_buffer.clear();
        renderer.show(&mut stdout);

        sleep(FRAME_TIME);
        time += FRAME_TIME.as_secs_f32();
    }

    write!(stdout, "{}{}", termion::cursor::Show, termion::screen::ToMainScreen).unwrap();
}
