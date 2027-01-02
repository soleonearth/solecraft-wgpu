use glam::{IVec2, IVec3};

use crate::{
    chunk::{
        FACE_DIRECTIONS, MAX_SECTIONS_PER_COLUMN, SECTION_SIZE, column::ChunkColumn,
        meshing::build_section_mesh,
    },
    mesh::MeshData,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SectionKey {
    pub column: usize,
    pub level: usize,
}

pub struct World {
    radius: u32,
    #[allow(unused)]
    seed: u64,
    columns: Box<[ChunkColumn]>,
}

impl World {
    pub fn new(radius: u32, seed: u64) -> Self {
        let edge = i32::try_from(radius).expect("World radius exceeds the chunk coordinate range");

        let columns = (-edge..=edge)
            .flat_map(|z| (-edge..=edge).map(move |x| IVec2::new(x, z)))
            .map(|coords| ChunkColumn::generate(coords, seed))
            .collect();

        Self {
            radius,
            seed,
            columns,
        }
    }

    pub fn width_blocks(&self) -> usize {
        self.diameter() * SECTION_SIZE
    }

    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    pub fn section_mesh(&self, section: SectionKey) -> MeshData {
        build_section_mesh(self, self.column_coords(section.column), section.level)
    }

    pub fn is_solid(&self, block: IVec3) -> bool {
        self.voxel_location(block)
            .is_some_and(|(section, local)| self.columns[section.column].solid(local))
    }

    pub fn set_block(&mut self, block: IVec3, solid: bool) -> Vec<SectionKey> {
        let Some((section, local)) = self.voxel_location(block) else {
            return Vec::new();
        };
        if !self.columns[section.column].set_block(local, solid) {
            return Vec::new();
        }

        let mut affected = vec![section];
        for direction in FACE_DIRECTIONS {
            if let Some((neighbor, local)) = self.voxel_location(block + direction)
                && neighbor != section
                && self.columns[neighbor.column].solid(local)
            {
                affected.push(neighbor);
            }
        }
        affected
    }

    fn voxel_location(&self, block: IVec3) -> Option<(SectionKey, IVec3)> {
        let level = usize::try_from(block.y).ok()? / SECTION_SIZE;
        if level >= MAX_SECTIONS_PER_COLUMN {
            return None;
        }
        let (column, local) = self.block_location(IVec2::new(block.x, block.z))?;

        Some((
            SectionKey { column, level },
            IVec3::new(local.x, block.y, local.y),
        ))
    }

    fn diameter(&self) -> usize {
        self.radius as usize * 2 + 1
    }

    fn column_index(&self, coords: IVec2) -> Option<usize> {
        if coords.x.unsigned_abs() > self.radius || coords.y.unsigned_abs() > self.radius {
            return None;
        }

        let x = (i64::from(coords.x) + i64::from(self.radius)) as usize;
        let z = (i64::from(coords.y) + i64::from(self.radius)) as usize;

        Some(z * self.diameter() + x)
    }

    fn column_coords(&self, index: usize) -> IVec2 {
        let diameter = self.diameter();
        let x = ((index % diameter) as i64 - i64::from(self.radius)) as i32;
        let z = ((index / diameter) as i64 - i64::from(self.radius)) as i32;

        IVec2::new(x, z)
    }

    fn block_location(&self, block_xz: IVec2) -> Option<(usize, IVec2)> {
        let size = IVec2::splat(SECTION_SIZE as i32);
        let index = self.column_index(block_xz.div_euclid(size))?;
        Some((index, block_xz.rem_euclid(size)))
    }

    pub(crate) fn height_at(&self, block_xz: IVec2) -> Option<i32> {
        let (index, local) = self.block_location(block_xz)?;
        Some(self.columns[index].height(local.x as usize, local.y as usize))
    }

    pub(super) fn column(&self, coords: IVec2) -> Option<&ChunkColumn> {
        self.column_index(coords).map(|index| &self.columns[index])
    }
}
