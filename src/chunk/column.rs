use std::array;

use glam::{DVec2, IVec2, IVec3};

use super::{MAX_SECTIONS_PER_COLUMN, SECTION_SIZE, terrain};

type SectionBlocks = [[u16; SECTION_SIZE]; SECTION_SIZE];

pub struct ChunkColumn {
    pub sections: [Option<Box<SectionBlocks>>; MAX_SECTIONS_PER_COLUMN],
}

impl ChunkColumn {
    pub(super) fn generate(coords: IVec2, seed: u64) -> Self {
        let origin = coords.as_dvec2() * SECTION_SIZE as f64;
        let heights: [[i32; SECTION_SIZE]; SECTION_SIZE] = array::from_fn(|z| {
            array::from_fn(|x| terrain::height(origin + DVec2::new(x as f64, z as f64), seed))
        });

        let highest = heights.iter().flatten().copied().max().unwrap_or(0);

        let sections = array::from_fn(|level| {
            let bottom = (level * SECTION_SIZE) as i32;
            (highest > bottom).then(|| {
                Box::new(heights.map(|row| {
                    row.map(|height| {
                        let filled = (height - bottom).clamp(0, SECTION_SIZE as i32);
                        ((1_u32 << filled) - 1) as u16
                    })
                }))
            })
        });

        Self { sections }
    }

    pub(super) fn has_section(&self, level: usize) -> bool {
        self.sections[level].is_some()
    }

    pub(super) fn block_mask(&self, level: usize, x: usize, z: usize) -> u16 {
        self.sections
            .get(level)
            .and_then(Option::as_deref)
            .map_or(0, |blocks| blocks[z][x])
    }

    pub(super) fn height(&self, x: usize, z: usize) -> i32 {
        for level in (0..MAX_SECTIONS_PER_COLUMN).rev() {
            let mask = self.block_mask(level, x, z);
            if mask != 0 {
                return (level * SECTION_SIZE) as i32 + (u16::BITS - mask.leading_zeros()) as i32;
            }
        }
        0
    }

    pub(super) fn solid(&self, block: IVec3) -> bool {
        let x = block.x as usize;
        let y = block.y as usize;
        let z = block.z as usize;
        self.block_mask(y / SECTION_SIZE, x, z) & (1 << (y % SECTION_SIZE)) != 0
    }

    pub(super) fn set_block(&mut self, block: IVec3, solid: bool) -> bool {
        if self.solid(block) == solid {
            return false;
        }

        let y = block.y as usize;
        let blocks = self.sections[y / SECTION_SIZE]
            .get_or_insert_with(|| Box::new([[0; SECTION_SIZE]; SECTION_SIZE]));
        let mask = &mut blocks[block.z as usize][block.x as usize];
        let bit = 1 << (y % SECTION_SIZE);
        if solid {
            *mask |= bit;
        } else {
            *mask &= !bit;
        }
        true
    }
}
