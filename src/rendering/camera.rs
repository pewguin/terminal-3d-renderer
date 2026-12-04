use glam::{Mat4, Quat, Vec2, Vec3, Vec4Swizzles, camera::lh};

use crate::math::transform::Transform;

pub const SCALE: f32 = 20.0;
pub struct Camera {
    width: f32,
    height: f32,
    project: Mat4,
    transform: Transform
}
impl Camera {
    pub fn new(position: Vec3, screen_width: u16, screen_height: u16) -> Self {
        let width = screen_width as f32;
        let height = screen_height as f32;

        let project = lh::proj::vulkan::perspective(
            90.0_f32.to_radians(),
            width / height,
            0.1,
            1000.0,
            );

        Self { 
            width,
            height,
            project,
            transform: Transform::new(position, Quat::IDENTITY, Vec3::ONE),
        }
    }

    pub fn project(&self, v: Vec3) -> Vec2 {
        let view = self.transform.matrix() * v.extend(1.0);
        let clip = self.project * view;
        let ndc = clip.xy() / clip.w;
        let screen = Vec2::new((ndc.x + 1.0) * 0.5 * self.width, (ndc.y + 1.0) * 0.5 * self.height);

        screen
    }
}
