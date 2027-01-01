use std::array;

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

    // Neighbors are order +X, -X, +Y, -Y, +Z, -Z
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
}
