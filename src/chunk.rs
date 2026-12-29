use std::array;

use wgpu::{
    BufferUsages, Device,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::mesh::{Mesh, Vertex};

const SECTION_SIZE: usize = 16;

pub struct ChunkSection {
    blocks: [[[bool; SECTION_SIZE]; SECTION_SIZE]; SECTION_SIZE],
}

impl ChunkSection {
    pub fn new() -> Self {
        Self {
            blocks: array::from_fn(|_| array::from_fn(|_| array::from_fn(|_| rand::random()))),
        }
    }

    pub fn is_solid(&self, x: i32, y: i32, z: i32) -> bool {
        if x < 0
            || y < 0
            || z < 0
            || x >= SECTION_SIZE as i32
            || y >= SECTION_SIZE as i32
            || z >= SECTION_SIZE as i32
        {
            return false;
        }

        self.blocks[x as usize][y as usize][z as usize]
    }

    pub fn mesh(&self, device: &Device) -> Mesh {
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

                        if self.is_solid(x as i32 + dir[0], y as i32 + dir[1], z as i32 + dir[2]) {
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
