use std::array;

use glam::{IVec3, Vec3};

use super::World;

impl World {
    pub fn raycast(
        &self,
        origin: Vec3,
        direction: Vec3,
        reach: f32,
    ) -> Option<(IVec3, Option<IVec3>)> {
        let direction = direction.normalize_or_zero();
        if direction == Vec3::ZERO {
            return None;
        }

        let mut block = origin.floor().as_ivec3();
        let step = direction.signum().as_ivec3();
        let first_boundary = (block + step.max(IVec3::ZERO)).as_vec3();
        let stride = direction.abs().recip();
        let mut next: [f32; 3] = array::from_fn(|axis| {
            if direction[axis] == 0.0 {
                f32::INFINITY
            } else {
                (first_boundary[axis] - origin[axis]) / direction[axis]
            }
        });
        let mut previous = None;

        loop {
            if self.block(block).is_solid() {
                return Some((block, previous));
            }

            let axis = if next[0] <= next[1] && next[0] <= next[2] {
                0
            } else if next[1] <= next[2] {
                1
            } else {
                2
            };

            if next[axis] > reach {
                return None;
            }
            previous = Some(block);
            block[axis] += step[axis];
            next[axis] += stride[axis];
        }
    }
}
