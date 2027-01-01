use crate::{
    chunk::SECTION_SIZE,
    mesh::{MeshData, Vertex},
};

use super::section::ChunkSection;

const FACES: [([i32; 3], [[f32; 3]; 4]); 6] = [
    // +X
    (
        [1, 0, 0],
        [
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
        ],
    ),
    // -X
    (
        [-1, 0, 0],
        [
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0],
        ],
    ),
    // +Y
    (
        [0, 1, 0],
        [
            [0.0, 1.0, 1.0],
            [1.0, 1.0, 1.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
    ),
    // -Y
    (
        [0, -1, 0],
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 0.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    ),
    // +Z
    (
        [0, 0, 1],
        [
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.0, 0.0, 1.0],
        ],
    ),
    // -Z
    (
        [0, 0, -1],
        [
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, 0.0, 0.0],
        ],
    ),
];

pub(super) fn build_section_mesh(
    section: &ChunkSection,
    neighbors: &[Option<&ChunkSection>; 6],
) -> MeshData {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    for x in 0..SECTION_SIZE as i32 {
        for y in 0..SECTION_SIZE as i32 {
            for z in 0..SECTION_SIZE as i32 {
                if !section.is_solid(x, y, z) {
                    continue;
                }

                for (direction, corners) in &FACES {
                    let [dx, dy, dz] = *direction;
                    if section.is_solid_with_neighbors(x + dx, y + dy, z + dz, neighbors) {
                        continue;
                    }

                    let base = vertices.len() as u32;
                    let normal = direction.map(|axis| axis as f32);

                    vertices.extend(corners.map(|corner| Vertex {
                        position: [
                            x as f32 + corner[0],
                            y as f32 + corner[1],
                            z as f32 + corner[2],
                        ],
                        normal,
                    }));
                    indices.extend_from_slice(&[
                        base,
                        base + 1,
                        base + 2,
                        base,
                        base + 2,
                        base + 3,
                    ]);
                }
            }
        }
    }

    MeshData {
        vertices: vertices.into_boxed_slice(),
        indices: indices.into_boxed_slice(),
    }
}
