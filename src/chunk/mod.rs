mod block;
mod column;
mod meshing;
mod occlusion;
mod raycast;
mod terrain;
mod world;

use glam::IVec3;

pub use block::Block;
pub use world::{SectionKey, World};

pub const SECTION_SIZE: usize = 16;
pub const MAX_SECTIONS_PER_COLUMN: usize = 16;
pub const COLUMN_HEIGHT: usize = MAX_SECTIONS_PER_COLUMN * SECTION_SIZE;
pub const SEA_LEVEL: i32 = 56;

const FACE_DIRECTIONS: [IVec3; 6] = [
    IVec3::X,
    IVec3::NEG_X,
    IVec3::Y,
    IVec3::NEG_Y,
    IVec3::Z,
    IVec3::NEG_Z,
];
