use std::array;

use glam::IVec2;

use crate::mesh::{MeshData, SectionMeshData, Vertex};

use super::{Block, FACE_DIRECTIONS, SECTION_SIZE, World};

const SIDE_FACES: [(usize, IVec2); 4] = [
    (0, IVec2::X),
    (1, IVec2::NEG_X),
    (4, IVec2::Y),
    (5, IVec2::NEG_Y),
];
const TOP_FACE: usize = 2;
const BOTTOM_FACE: usize = 3;

const FACE_CORNERS: [[[f32; 3]; 4]; 6] = [
    // +X
    [
        [1.0, 0.0, 0.0],
        [1.0, 1.0, 0.0],
        [1.0, 1.0, 1.0],
        [1.0, 0.0, 1.0],
    ],
    // -X
    [
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 1.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0],
    ],
    // +Y
    [
        [0.0, 1.0, 1.0],
        [1.0, 1.0, 1.0],
        [1.0, 1.0, 0.0],
        [0.0, 1.0, 0.0],
    ],
    // -Y
    [
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 1.0],
        [0.0, 0.0, 1.0],
    ],
    // +Z
    [
        [1.0, 0.0, 1.0],
        [1.0, 1.0, 1.0],
        [0.0, 1.0, 1.0],
        [0.0, 0.0, 1.0],
    ],
    // -Z
    [
        [0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [1.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
    ],
];

#[derive(Default)]
struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn add_face(&mut self, face: usize, origin: [i32; 3], size: [i32; 3], block: Block) {
        let base = self.vertices.len() as u32;
        let normal = FACE_DIRECTIONS[face].as_vec3().to_array();
        let color = block.color();

        self.vertices
            .extend(FACE_CORNERS[face].map(|corner| Vertex {
                position: [
                    origin[0] as f32 + corner[0] * size[0] as f32,
                    origin[1] as f32 + corner[1] * size[1] as f32,
                    origin[2] as f32 + corner[2] * size[2] as f32,
                ],
                normal,
                color,
            }));
        self.indices
            .extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn finish(self) -> MeshData {
        MeshData {
            vertices: self.vertices.into_boxed_slice(),
            indices: self.indices.into_boxed_slice(),
        }
    }
}

#[derive(Default)]
struct SectionMeshBuilder {
    opaque: MeshBuilder,
    water: MeshBuilder,
}

impl SectionMeshBuilder {
    fn add_runs(
        &mut self,
        face: usize,
        origin: [i32; 3],
        axis: usize,
        faces: [Block; SECTION_SIZE],
    ) {
        let mut start = 0;
        while start < SECTION_SIZE {
            let block = faces[start];
            if block == Block::Air {
                start += 1;
                continue;
            }

            let mut end = start + 1;
            while end < SECTION_SIZE && faces[end] == block {
                end += 1;
            }

            let mut position = origin;
            position[axis] += start as i32;
            let mut size = [1; 3];
            size[axis] = (end - start) as i32;
            let mesh = if block == Block::Water {
                &mut self.water
            } else {
                &mut self.opaque
            };
            mesh.add_face(face, position, size, block);
            start = end;
        }
    }

    fn finish(self) -> SectionMeshData {
        SectionMeshData {
            opaque: self.opaque.finish(),
            water: self.water.finish(),
        }
    }
}

pub(super) fn build_section_mesh(world: &World, coords: IVec2, level: usize) -> SectionMeshData {
    let column = world.column(coords).unwrap();

    if !column.has_section(level) {
        return SectionMeshData::default();
    }

    let neighbors =
        SIDE_FACES.map(|(face, direction)| (face, direction, world.column(coords + direction)));

    let below = level.checked_sub(1);
    let section_size = IVec2::splat(SECTION_SIZE as i32);
    let last = SECTION_SIZE - 1;
    let mut mesh = SectionMeshBuilder::default();

    for z in 0..SECTION_SIZE {
        let mut top = [[Block::Air; SECTION_SIZE]; SECTION_SIZE];
        let mut bottom = [[Block::Air; SECTION_SIZE]; SECTION_SIZE];

        for x in 0..SECTION_SIZE {
            let blocks = column.blocks(level, x, z);
            let uniform = blocks.iter().all(|&block| block == blocks[0]);
            if uniform && blocks[0] == Block::Air {
                continue;
            }

            let above = column.blocks(level + 1, x, z)[0];
            let below = below.map_or(Block::Air, |level| column.blocks(level, x, z)[last]);

            top[last][x] = visible_face(blocks[last], above);
            bottom[0][x] = visible_face(blocks[0], below);

            if !uniform {
                for y in 0..last {
                    top[y][x] = visible_face(blocks[y], blocks[y + 1]);
                    bottom[y + 1][x] = visible_face(blocks[y + 1], blocks[y]);
                }
            }

            for &(face, direction, neighbor) in &neighbors {
                let local = IVec2::new(x as i32, z as i32) + direction;
                let wrapped = local.rem_euclid(section_size);
                let source = if local == wrapped {
                    Some(column)
                } else {
                    neighbor
                };

                let adjacent = source.map_or(&[Block::Air; SECTION_SIZE], |column| {
                    column.blocks(level, wrapped.x as usize, wrapped.y as usize)
                });
                if blocks == adjacent {
                    continue;
                }

                let faces = array::from_fn(|y| visible_face(blocks[y], adjacent[y]));
                mesh.add_runs(face, [x as i32, 0, z as i32], 1, faces);
            }
        }

        for y in 0..SECTION_SIZE {
            let origin = [0, y as i32, z as i32];
            mesh.add_runs(TOP_FACE, origin, 0, top[y]);
            mesh.add_runs(BOTTOM_FACE, origin, 0, bottom[y]);
        }
    }

    mesh.finish()
}

fn visible_face(block: Block, adjacent: Block) -> Block {
    match block {
        Block::Water if adjacent == Block::Air => block,
        Block::Dirt | Block::Grass if !adjacent.is_solid() => block,
        _ => Block::Air,
    }
}
