use std::array;

use wgpu::{
    BufferUsages, Device,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::mesh::{Mesh, Vertex};

pub const SECTION_SIZE: usize = 16;

pub struct ChunkSection {
    blocks: [[[bool; SECTION_SIZE]; SECTION_SIZE]; SECTION_SIZE],
}

impl ChunkSection {
    pub fn new() -> Self {
        Self {
            blocks: array::from_fn(|_| array::from_fn(|_| array::from_fn(|_| rand::random()))),
        }
    }
    pub fn with_probability(prob: f32) -> Self {
        Self {
            blocks: array::from_fn(|_| {
                array::from_fn(|_| array::from_fn(|_| rand::random_range(0.0..1.0) < prob))
            }),
        }
    }

    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        let size = SECTION_SIZE as i32;
        if x >= 0 && x < size && y >= 0 && y < size && z >= 0 && z < size {
            return self.blocks[x as usize][y as usize][z as usize];
        }
        false
    }

    pub fn is_solid_with_neighbors(
        &self,
        x: i32,
        y: i32,
        z: i32,
        neighbors: &[Option<&Self>; 6],
    ) -> bool {
        let size = SECTION_SIZE as i32;

        if x >= 0 && x < size && y >= 0 && y < size && z >= 0 && z < size {
            return self.blocks[x as usize][y as usize][z as usize];
        }

        let (neighbor_index, nx, ny, nz) = if x >= size {
            (0, x - size, y, z)
        } else if x < 0 {
            (1, x + size, y, z)
        } else if y >= size {
            (2, x, y - size, z)
        } else if y < 0 {
            (3, x, y + size, z)
        } else if z >= size {
            (4, x, y, z - size)
        } else {
            (5, x, y, z + size)
        };

        neighbors[neighbor_index]
            .map(|section| section.is_solid(nx, ny, nz))
            .unwrap_or(false)
    }

    // order for neighboring section is +X, -X, +Y, -Y, +Z, -Z
    pub fn mesh(&self, device: &Device, neighbor_sections: [Option<&Self>; 6]) -> Mesh {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();

        const FACES: [([f32; 3], [[f32; 3]; 4]); 6] = [
            // +X
            (
                [1.0, 0.0, 0.0],
                [
                    [1.0, 0.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [1.0, 1.0, 1.0],
                    [1.0, 0.0, 1.0],
                ],
            ),
            // -X
            (
                [-1.0, 0.0, 0.0],
                [
                    [0.0, 0.0, 1.0],
                    [0.0, 1.0, 1.0],
                    [0.0, 1.0, 0.0],
                    [0.0, 0.0, 0.0],
                ],
            ),
            // +Y
            (
                [0.0, 1.0, 0.0],
                [
                    [0.0, 1.0, 1.0],
                    [1.0, 1.0, 1.0],
                    [1.0, 1.0, 0.0],
                    [0.0, 1.0, 0.0],
                ],
            ),
            // -Y
            (
                [0.0, -1.0, 0.0],
                [
                    [0.0, 0.0, 0.0],
                    [1.0, 0.0, 0.0],
                    [1.0, 0.0, 1.0],
                    [0.0, 0.0, 1.0],
                ],
            ),
            // +Z
            (
                [0.0, 0.0, 1.0],
                [
                    [1.0, 0.0, 1.0],
                    [1.0, 1.0, 1.0],
                    [0.0, 1.0, 1.0],
                    [0.0, 0.0, 1.0],
                ],
            ),
            // -Z
            (
                [0.0, 0.0, -1.0],
                [
                    [0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0],
                    [1.0, 1.0, 0.0],
                    [1.0, 0.0, 0.0],
                ],
            ),
        ];

        const DIRECTIONS: [[i32; 3]; 6] = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];

        for x in 0..SECTION_SIZE {
            for y in 0..SECTION_SIZE {
                for z in 0..SECTION_SIZE {
                    if !self.blocks[x][y][z] {
                        continue;
                    }

                    for (face, (normal, corners)) in FACES.iter().enumerate() {
                        let dir = DIRECTIONS[face];

                        if self.is_solid_with_neighbors(
                            x as i32 + dir[0],
                            y as i32 + dir[1],
                            z as i32 + dir[2],
                            &neighbor_sections,
                        ) {
                            continue;
                        }

                        let base = vertices.len() as u32;

                        for corner in corners {
                            vertices.push(Vertex {
                                position: [
                                    x as f32 + corner[0],
                                    y as f32 + corner[1],
                                    z as f32 + corner[2],
                                ],
                                normal: *normal,
                            });
                        }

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

        let vertex_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Vertex Buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: BufferUsages::VERTEX,
        });

        let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Index Buffer"),
            contents: bytemuck::cast_slice(&indices),
            usage: BufferUsages::INDEX,
        });

        Mesh {
            vertex_buffer,
            index_buffer,
            num_elements: indices.len() as u32,
        }
    }
}
