use std::ops;
use glam::{Mat4, Vec3};

use crate::rendering::character::TextColor;

#[derive(Debug, Copy, Clone)]
pub struct Triangle {
    pub verts: [Vec3; 3],
    pub color: TextColor
}

impl Triangle {
    pub fn from_vertexes(p0: Vec3, p1: Vec3, p2: Vec3, s: TextColor) -> Self {
        Self { verts: [p0, p1, p2], color: s }
    }

    pub fn from_array(p: [Vec3; 3], s: TextColor) -> Self {
        Self { verts: p, color: s }
    }

    pub fn avg_z(&self) -> f32 {
        return self.verts.iter().map(|v| v.z).sum::<f32>() / self.verts.len() as f32;
    }

    pub fn normal(&self) -> Vec3 {
        let ab = self.verts[1] - self.verts[0];
        let ac = self.verts[2] - self.verts[0];
        ab.cross(ac).normalize()
    }
}

impl ops::Mul<&Mat4> for Triangle {
    type Output = Self;
    fn mul(self, rhs: &Mat4) -> Self {
        Self::from_array(self.verts.map(|v| rhs.transform_point3(v)), self.color)
    }
}
