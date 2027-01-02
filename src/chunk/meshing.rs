use std::array;

use glam::{IVec2, IVec3};

use crate::mesh::{MeshData, SectionMeshData, Vertex};

use super::{
    Block, FACE_DIRECTIONS, SECTION_SIZE, World,
    occlusion::{FULL_LIGHT, SectionNeighbors},
};

const SIDE_FACES: [(usize, IVec2); 4] = [
    (0, IVec2::X),
    (1, IVec2::NEG_X),
    (4, IVec2::Y),
    (5, IVec2::NEG_Y),
];
const TOP_FACE: usize = 2;
const BOTTOM_FACE: usize = 3;

const FACE_CORNERS: [[[i32; 3]; 4]; 6] = [
    // +X
    [[1, 0, 0], [1, 1, 0], [1, 1, 1], [1, 0, 1]],
    // -X
    [[0, 0, 1], [0, 1, 1], [0, 1, 0], [0, 0, 0]],
    // +Y
    [[0, 1, 1], [1, 1, 1], [1, 1, 0], [0, 1, 0]],
    // -Y
    [[0, 0, 0], [1, 0, 0], [1, 0, 1], [0, 0, 1]],
    // +Z
    [[1, 0, 1], [1, 1, 1], [0, 1, 1], [0, 0, 1]],
    // -Z
    [[0, 0, 0], [0, 1, 0], [1, 1, 0], [1, 0, 0]],
];

#[derive(Clone, Copy, PartialEq, Eq)]
struct VisibleFace {
    block: Block,
    light: [u8; 4],
}

#[derive(Default)]
struct MeshBuilder {
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl MeshBuilder {
    fn add_face(&mut self, face: usize, origin: IVec3, size: IVec3, surface: VisibleFace) {
        let base = self.vertices.len() as u32;
        let normal = FACE_DIRECTIONS[face].as_vec3().to_array();
        let color = surface.block.color();

        for (corner, light) in FACE_CORNERS[face].into_iter().zip(surface.light) {
            self.vertices.push(Vertex {
                position: (origin + IVec3::from_array(corner) * size)
                    .as_vec3()
                    .to_array(),
                normal,
                color,
                ambient_occlusion: f32::from(light) / 3.0,
            });
        }

        // Flip the diagonal to reduce interpolation artifacts in the corner shading
        let [a, b, c, d] = surface.light;
        let triangles = if a + c > b + d {
            [0, 1, 3, 1, 2, 3]
        } else {
            [0, 1, 2, 0, 2, 3]
        };
        self.indices.extend(triangles.map(|index| base + index))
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
        origin: IVec3,
        axis: usize,
        blocks: [Block; SECTION_SIZE],
        neighbors: &SectionNeighbors<'_>,
    ) {
        if blocks == [Block::Air; SECTION_SIZE] {
            return;
        }

        let faces: [VisibleFace; SECTION_SIZE] = array::from_fn(|index| {
            let block = blocks[index];
            let light = if block.is_solid() {
                let mut position = origin;
                position[axis] += index as i32;
                neighbors.face_light(position, face, FACE_CORNERS[face])
            } else {
                FULL_LIGHT
            };
            VisibleFace { block, light }
        });

        let mut start = 0;
        while start < SECTION_SIZE {
            let surface = faces[start];
            if surface.block == Block::Air {
                start += 1;
                continue;
            }

            let mut end = start + 1;
            while end < SECTION_SIZE && faces[end] == surface {
                end += 1;
            }

            let mut position = origin;
            position[axis] += start as i32;
            let mut size = IVec3::ONE;
            size[axis] = (end - start) as i32;
            let mesh = if surface.block == Block::Water {
                &mut self.water
            } else {
                &mut self.opaque
            };
            mesh.add_face(face, position, size, surface);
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

    let neighbors = SectionNeighbors::new(world, coords, level);
    let sides = SIDE_FACES.map(|(face, direction)| (face, direction, neighbors.column(direction)));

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

            for &(face, direction, neighbor) in &sides {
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
                mesh.add_runs(
                    face,
                    IVec3::new(x as i32, 0, z as i32),
                    1,
                    faces,
                    &neighbors,
                );
            }
        }

        for y in 0..SECTION_SIZE {
            let origin = IVec3::new(0, y as i32, z as i32);
            mesh.add_runs(TOP_FACE, origin, 0, top[y], &neighbors);
            mesh.add_runs(BOTTOM_FACE, origin, 0, bottom[y], &neighbors);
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
