use glam::Quat;

use crate::debug::debug_logger::log;
use crate::interface::parsing::command_parser::{InterpolationKind, Transformation, TransformationKind};
use crate::math::mesh::Mesh;
use crate::math::transform::Transform;

#[derive(Clone, Debug)]
pub struct Object {
    pub mesh: Mesh,
    pub active_commands: Vec<Transformation>,
    pub transform: Transform,
}

impl Object {
    pub fn new(m: Mesh) -> Object {
        Object {
            mesh: m,
            active_commands: Vec::new(),
            transform: Transform::IDENTITY
        }
    }

    pub fn add_command(&mut self, command: Transformation) {
        self.active_commands.push(command);
    }
    
    pub fn pass_time(&mut self, time: f32) {
        for cmd in self.active_commands.iter_mut() {
            cmd.time += time;
        }
    }

    pub fn get_transformed_mesh(&mut self) -> Mesh {
        let mut t = Transform::IDENTITY;

        for transform in &self.active_commands {
            let amount = match transform.interpolation {
                InterpolationKind::Instant => transform.amount,
                InterpolationKind::Linear { duration } => (transform.time / duration).min(1.0).max(0.0) * transform.amount,
                InterpolationKind::Continuous => transform.time * transform.amount,
                InterpolationKind::Oscillation { period: _ } => todo!(),
            };

            let vec = transform.axes.to_vec3() * amount;

            match transform.kind {
                TransformationKind::Translate => { t.translation += vec },
                TransformationKind::Rotate => { t.rotation = Quat::from_euler(glam::EulerRot::XYZ, vec.x, vec.y, vec.z) * t.rotation },
                TransformationKind::Scale => { t.scale *= vec },
            }

            log(6, format!("t={:?} a={}", &t, amount));
        }

        self.mesh.transformed(&(self.transform.matrix() * t.matrix()))
    }
}
