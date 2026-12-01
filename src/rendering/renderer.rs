use std::{cmp::Ordering, collections::HashMap, io::Write, time::Duration};

use crate::{debug::debug_logger::log, interface::input::ActiveCommand, math::{mesh::Mesh, triangle::Triangle, vector::Vector, vertex::Vertex}, rendering::{camera::Camera, object::{self, Object}, point::Point, rasterizer::draw_triangle, screen_buffer::ScreenBuffer}};

pub struct Renderer {
    buffer: ScreenBuffer,
    pub camera: Camera,
    objects: Vec<Object>
}

impl Renderer {
    pub fn new(width: u16, height: u16) -> Self {
        let buffer = ScreenBuffer::new(width, height);
        let camera = Camera::new(Vertex::new(0.0, 0.0, -50.0), buffer.pixel_width, buffer.pixel_height);
        Self {
            buffer,
            camera,
            objects: Vec::new(),
        }
    }

    pub fn update(&mut self, time: Duration) {
        for object in self.objects.iter_mut() {
            object.pass_time(time);
        }
    }

    pub fn add_object(&mut self, object: Object) {
        self.objects.push(object);
    }

    pub fn order_tris_by_z(tris: &mut Vec<Triangle>) {
        tris.sort_by(|t, o| {
            if t.avg_z() > o.avg_z() {
                return Ordering::Less
            } else if t.avg_z() < o.avg_z() {
                return Ordering::Greater
            }
            Ordering::Equal
        });
    }

    pub fn render(&mut self) {
        self.clear_buffer();
        let mut tris = self.objects.iter_mut().flat_map(|o| o.apply_commands().tris.clone()).collect();
        Self::order_tris_by_z(&mut tris);
        log(8, format!("there are {} tris", tris.len()));
        for tri in tris {
            log(9, format!("Im drawing this one!"));
            draw_triangle(&mut self.buffer, &tri, &self.camera);
        }
    }

    pub fn show<W: Write>(&self, to: &mut W) {
        self.buffer.write(to);
    }

    pub fn add_command(&mut self, index: usize, command: ActiveCommand) {
        self.objects[index].add_command(command);
    }

    pub fn clear_buffer(&mut self) {
        self.buffer.clear();
    }

    pub fn add_lines(&mut self, lines: Vec<(i32, String)>) {
        for (i, line) in lines {
            self.buffer.fill_string(&line, 0, i as u16);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::rendering::renderer::Renderer;

    #[test]
    fn add_lines_functions() {
        let mut rend = Renderer::new(10, 10);

        rend.render();
        rend.add_lines(vec![(0, "whats up"), (1, "other"), (4, "another")].iter().map(|c| (c.0, c.1.to_string())).collect());

        let mut output = Vec::new();
        rend.show(&mut output);
        let s = String::from_utf8(output).unwrap();

        println!("{}", s);

        assert!(s.contains('w'));
    }
}
