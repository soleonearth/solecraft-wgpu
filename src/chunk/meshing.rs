use glam::IVec2;

use crate::mesh::{MeshData, Vertex};

use super::{FACE_DIRECTIONS, SECTION_SIZE, World};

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
    fn add_face(&mut self, face: usize, origin: [i32; 3], size: [i32; 3]) {
        let base = self.vertices.len() as u32;
        let normal = FACE_DIRECTIONS[face].as_vec3().to_array();

        self.vertices
            .extend(FACE_CORNERS[face].map(|corner| Vertex {
                position: [
                    origin[0] as f32 + corner[0] * size[0] as f32,
                    origin[1] as f32 + corner[1] * size[1] as f32,
                    origin[2] as f32 + corner[2] * size[2] as f32,
                ],
                normal,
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

pub(super) fn build_section_mesh(world: &World, coords: IVec2, level: usize) -> MeshData {
    let column = world.column(coords).unwrap();

    if !column.has_section(level) {
        return MeshData::default();
    }

    let origin = coords * SECTION_SIZE as i32;
    let neighbors =
        SIDE_FACES.map(|(face, direction)| (face, direction, world.column(coords + direction)));

    let below = level.checked_sub(1);
    let mut mesh = MeshBuilder::default();

    for z in 0..SECTION_SIZE {
        let mut top = [0; SECTION_SIZE];
        let mut bottom = [0; SECTION_SIZE];

        for x in 0..SECTION_SIZE {
            let blocks = column.block_mask(level, x, z);
            if blocks == 0 {
                continue;
            }

            let above_boundary = (column.block_mask(level + 1, x, z) & 1) << (SECTION_SIZE - 1);
            let below_boundary =
                below.map_or(0, |level| column.block_mask(level, x, z)) >> (SECTION_SIZE - 1);
            top[x] = blocks & !((blocks >> 1) | above_boundary);
            bottom[x] = blocks & !((blocks << 1) | below_boundary);

            for &(face, direction, neighbor) in &neighbors {
                let local = IVec2::new(x as i32, z as i32) + direction;
                let size = IVec2::splat(SECTION_SIZE as i32);
                let wrapped = local.rem_euclid(size);
                let source = if local == wrapped {
                    Some(column)
                } else {
                    neighbor
                };

                let adjacent = source.map_or(0, |column| {
                    column.block_mask(level, wrapped.x as usize, wrapped.y as usize)
                });

                let mut exposed = blocks & !adjacent;
                while exposed != 0 {
                    let y = exposed.trailing_zeros();
                    let height = (exposed >> y).trailing_ones();

                    mesh.add_face(
                        face,
                        [origin.x + x as i32, y as i32, origin.y + z as i32],
                        [1, height as i32, 1],
                    );
                    let run = (((1u32 << height) - 1) << y) as u16;
                    exposed &= !run;
                }
            }
        }

        add_horizontal_faces(&mut mesh, TOP_FACE, top, origin + IVec2::new(0, z as i32));
        add_horizontal_faces(
            &mut mesh,
            BOTTOM_FACE,
            bottom,
            origin + IVec2::new(0, z as i32),
        );
    }

    mesh.finish()
}

fn add_horizontal_faces(
    mesh: &mut MeshBuilder,
    face: usize,
    mut row: [u16; SECTION_SIZE],
    origin: IVec2,
) {
    for x in 0..SECTION_SIZE {
        while row[x] != 0 {
            let y = row[x].trailing_zeros();
            let bit = 1 << y;
            let mut end = x;
            while end < SECTION_SIZE && row[end] & bit != 0 {
                row[end] &= !bit;
                end += 1;
            }
            mesh.add_face(
                face,
                [origin.x + x as i32, y as i32, origin.y],
                [(end - x) as i32, 1, 1],
            );
        }
    }
}
