use std::ops;
use glam::Mat4;

use crate::math::triangle::Triangle;

#[derive(Debug, Clone)]
pub struct Mesh {
    pub tris: Vec<Triangle>,
}

impl Mesh {
    pub fn new(tris: Vec<Triangle>) -> Self {
        Self { tris }
    }

    pub fn transformed(&self, mat: &Mat4) -> Self {
        Self::new(self.tris.iter().cloned().map(|t| t * mat).collect())
    }
}

