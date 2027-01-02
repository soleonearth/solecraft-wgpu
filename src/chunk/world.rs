use glam::{IVec2, IVec3};

use crate::mesh::SectionMeshData;

use super::{
    Block, MAX_SECTIONS_PER_COLUMN, SECTION_SIZE, column::ChunkColumn, meshing::build_section_mesh,
};

const COLUMN_NEIGHBORS: [IVec2; 4] = [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SectionKey {
    pub column: usize,
    pub level: usize,
}

pub struct World {
    radius: u32,
    seed: u64,
    center: IVec2,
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
            center: IVec2::ZERO,
            columns,
        }
    }

    pub fn width_blocks(&self) -> usize {
        self.diameter() * SECTION_SIZE
    }

    pub fn column_count(&self) -> usize {
        self.columns.len()
    }

    pub fn recenter(&mut self, block_xz: IVec2) -> Vec<usize> {
        let center = block_xz.div_euclid(IVec2::splat(SECTION_SIZE as i32));
        let previous_center = self.center;
        if center == previous_center {
            return Vec::new();
        }

        self.center = center;
        let mut changed = Vec::new();

        for index in 0..self.columns.len() {
            let previous = self.column_coords_at(index, previous_center);
            let coords = self.column_coords(index);

            if coords != previous {
                self.columns[index] = ChunkColumn::generate(coords, self.seed);
                changed.push(index);
            } else if COLUMN_NEIGHBORS.iter().any(|&direction| {
                let neighbor = coords + direction;
                self.contains_column(neighbor, previous_center)
                    != self.contains_column(neighbor, center)
            }) {
                changed.push(index);
            }
        }

        changed
    }

    pub fn section_mesh(&self, section: SectionKey) -> SectionMeshData {
        build_section_mesh(self, self.column_coords(section.column), section.level)
    }

    pub fn block(&self, position: IVec3) -> Block {
        self.voxel_location(position)
            .map_or(Block::Air, |(section, local)| {
                self.columns[section.column].block(local)
            })
    }

    pub fn set_block(&mut self, position: IVec3, block: Block) -> Vec<SectionKey> {
        let Some((section, local)) = self.voxel_location(position) else {
            return Vec::new();
        };
        let Some(previous) = self.columns[section.column].set_block(local, block) else {
            return Vec::new();
        };

        let occlusion_changed = previous.is_solid() != block.is_solid();
        let mut affected = vec![section];
        for z in -1..=1 {
            for y in -1..=1 {
                for x in -1..1 {
                    let offset = IVec3::new(x, y, z);
                    let Some((neighbor, local)) = self.voxel_location(position + offset) else {
                        continue;
                    };
                    if affected.contains(&neighbor) {
                        continue;
                    }
                    let adjacent = self.columns[neighbor.column].block(local);
                    let shares_face = x.abs() + y.abs() + z.abs() == 1;
                    if (shares_face && adjacent != Block::Air)
                        || (occlusion_changed && adjacent.is_solid())
                    {
                        affected.push(neighbor);
                    }
                }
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

    fn contains_column(&self, coords: IVec2, center: IVec2) -> bool {
        coords.x.abs_diff(center.x) <= self.radius && coords.y.abs_diff(center.y) <= self.radius
    }

    fn column_index(&self, coords: IVec2) -> Option<usize> {
        if !self.contains_column(coords, self.center) {
            return None;
        }

        let diameter = self.diameter() as i64;
        let radius = i64::from(self.radius);
        let x = (i64::from(coords.x) + radius).rem_euclid(diameter) as usize;
        let z = (i64::from(coords.y) + radius).rem_euclid(diameter) as usize;

        Some(z * self.diameter() + x)
    }

    pub(crate) fn column_coords(&self, index: usize) -> IVec2 {
        self.column_coords_at(index, self.center)
    }

    fn column_coords_at(&self, index: usize, center: IVec2) -> IVec2 {
        let diameter = self.diameter();
        let radius = i64::from(self.radius);
        let center_x = i64::from(center.x);
        let center_z = i64::from(center.y);

        let x =
            center_x - radius + ((index % diameter) as i64 - center_x).rem_euclid(diameter as i64);
        let z =
            center_z - radius + ((index / diameter) as i64 - center_z).rem_euclid(diameter as i64);

        IVec2::new(x as i32, z as i32)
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
