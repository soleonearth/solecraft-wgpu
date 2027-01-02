use std::array;

use glam::{IVec2, IVec3};
use rand::{RngExt, SeedableRng, rngs::StdRng};

use crate::chunk::{COLUMN_HEIGHT, MAX_SECTIONS_PER_COLUMN, SECTION_SIZE};

const SAMPLE_SPACING: i32 = SECTION_SIZE as i32 * 4;
type SectionBlocks = [[u16; SECTION_SIZE]; SECTION_SIZE];

pub struct ChunkColumn {
    pub sections: [Option<Box<SectionBlocks>>; MAX_SECTIONS_PER_COLUMN],
}

impl ChunkColumn {
    pub(super) fn generate(coords: IVec2, seed: u64) -> Self {
        let spacing = IVec2::splat(SAMPLE_SPACING);
        let origin = coords * SECTION_SIZE as i32;
        let cell = origin.div_euclid(spacing);
        let cell_offset = origin.rem_euclid(spacing);
        let min_height = (COLUMN_HEIGHT / 8) as i32;
        let max_height = (COLUMN_HEIGHT / 3) as i32;

        let [h00, h10, h01, h11] = [IVec2::ZERO, IVec2::X, IVec2::Y, IVec2::ONE].map(|offset| {
            let point = cell + offset;
            let mut sample_seed = [0; 32];
            sample_seed[..8].copy_from_slice(&seed.to_le_bytes());
            sample_seed[8..12].copy_from_slice(&point.x.to_le_bytes());
            sample_seed[12..16].copy_from_slice(&point.y.to_le_bytes());
            StdRng::from_seed(sample_seed).random_range(min_height..=max_height)
        });

        let heights: [[i32; SECTION_SIZE]; SECTION_SIZE] = array::from_fn(|z| {
            let tz = cell_offset.y + z as i32;
            array::from_fn(|x| {
                let tx = cell_offset.x + x as i32;
                let near = h00 * (SAMPLE_SPACING - tx) + h10 * tx;
                let far = h01 * (SAMPLE_SPACING - tx) + h11 * tx;

                (near * (SAMPLE_SPACING - tz) + far * tz) / (SAMPLE_SPACING * SAMPLE_SPACING)
            })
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

    #[allow(unused)]
    pub(super) fn solid(&self, block: IVec3) -> bool {
        let x = block.x as usize;
        let y = block.y as usize;
        let z = block.z as usize;
        self.block_mask(y / SECTION_SIZE, x, z) & (1 << (y % SECTION_SIZE)) != 0
    }

    #[allow(unused)]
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
