use std::array;

use glam::{IVec2, IVec3, Vec3Swizzles};

use super::{COLUMN_HEIGHT, FACE_DIRECTIONS, SECTION_SIZE, World, column::ChunkColumn};

pub(super) const FULL_LIGHT: [u8; 4] = [3; 4];

const AXES: [IVec3; 3] = [IVec3::X, IVec3::Y, IVec3::Z];
const FACE_AXES: [(usize, usize); 6] = [(1, 2), (1, 2), (0, 2), (0, 2), (0, 1), (0, 1)];

pub(super) struct SectionNeighbors<'a> {
    columns: [[Option<&'a ChunkColumn>; 3]; 3],
    bottom_y: i32,
}

impl<'a> SectionNeighbors<'a> {
    pub fn new(world: &'a World, coords: IVec2, level: usize) -> Self {
        Self {
            columns: array::from_fn(|z| {
                array::from_fn(|x| world.column(coords + IVec2::new(x as i32 - 1, z as i32 - 1)))
            }),
            bottom_y: (level * SECTION_SIZE) as i32,
        }
    }

    pub fn column(&self, offset: IVec2) -> Option<&'a ChunkColumn> {
        self.columns[(offset.y + 1) as usize][(offset.x + 1) as usize]
    }

    pub fn face_light(&self, position: IVec3, face: usize, corners: [[i32; 3]; 4]) -> [u8; 4] {
        let outside = position + FACE_DIRECTIONS[face];
        if !(0..COLUMN_HEIGHT as i32).contains(&(self.bottom_y + outside.y)) {
            return FULL_LIGHT;
        }

        let (u, v) = FACE_AXES[face];
        let u_offsets = [-AXES[u], AXES[u]];
        let v_offsets = [-AXES[v], AXES[v]];
        let u_sides = u_offsets.map(|offset| self.is_solid(outside + offset));
        let v_sides = v_offsets.map(|offset| self.is_solid(outside + offset));

        corners.map(|corner| {
            let u_index = corner[u] as usize;
            let v_index = corner[v] as usize;
            let side_a = u_sides[u_index];
            let side_b = v_sides[v_index];
            if side_a && side_b {
                return 0;
            }
            let diagonal = self.is_solid(outside + u_offsets[u_index] + v_offsets[v_index]);
            3 - u8::from(side_a) - u8::from(side_b) - u8::from(diagonal)
        })
    }

    fn is_solid(&self, position: IVec3) -> bool {
        let size = SECTION_SIZE as i32;
        let offset = position.xz().div_euclid(IVec2::splat(size));
        self.column(offset).is_some_and(|column| {
            column
                .block(IVec3::new(
                    position.x.rem_euclid(size),
                    self.bottom_y + position.y,
                    position.z.rem_euclid(size),
                ))
                .is_solid()
        })
    }
}
