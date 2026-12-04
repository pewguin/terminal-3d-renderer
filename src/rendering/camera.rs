use glam::{Mat4, Vec2, Vec3, camera::lh};

use crate::math::transform::Transform;

pub const SCALE: f32 = 20.0;
pub struct Camera {
    width: f32,
    height: f32,
    project: Mat4,
    transform: Transform
}
impl Camera {
    pub fn new(origin: Vec3, screen_width: u16, screen_height: u16) -> Self {
        let width = screen_width as f32;
        let height = screen_height as f32;

        let project = lh::proj::directx::perspective_infinite(
            90.0_f32.to_radians(),
            width / height,
            0.0
            );

        Self { 
            width,
            height,
            project,
            transform: Transform::IDENTITY,
        }
    }

    pub fn project(&self, v: Vec3) -> Vec2 {
        self.project.transform_point3(v).truncate().into()

        // Vec2::new(x * self.width, y * self.height)
    }
}
