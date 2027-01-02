use std::array;

use glam::{DVec2, IVec2, IVec3};

use super::{Block, MAX_SECTIONS_PER_COLUMN, SEA_LEVEL, SECTION_SIZE, terrain};

type SectionBlocks = [[[Block; SECTION_SIZE]; SECTION_SIZE]; SECTION_SIZE];

pub struct ChunkColumn {
    pub sections: [Option<Box<SectionBlocks>>; MAX_SECTIONS_PER_COLUMN],
}

impl ChunkColumn {
    pub(super) fn generate(coords: IVec2, seed: u64) -> Self {
        let origin = coords.as_dvec2() * SECTION_SIZE as f64;
        let heights: [[i32; SECTION_SIZE]; SECTION_SIZE] = array::from_fn(|z| {
            array::from_fn(|x| terrain::height(origin + DVec2::new(x as f64, z as f64), seed))
        });

        let highest = heights
            .iter()
            .flatten()
            .copied()
            .max()
            .unwrap_or(0)
            .max(SEA_LEVEL);

        let sections = array::from_fn(|level| {
            let bottom = (level * SECTION_SIZE) as i32;
            (highest > bottom).then(|| {
                Box::new(heights.map(|row| {
                    row.map(|height| {
                        let surface_y = height - 1;
                        array::from_fn(|y| {
                            let y = bottom + y as i32;
                            if y < surface_y {
                                Block::Dirt
                            } else if y == surface_y {
                                Block::Grass
                            } else if y < SEA_LEVEL {
                                Block::Water
                            } else {
                                Block::Air
                            }
                        })
                    })
                }))
            })
        });

        Self { sections }
    }

    pub(super) fn has_section(&self, level: usize) -> bool {
        self.sections[level].is_some()
    }

    pub(super) fn blocks(&self, level: usize, x: usize, z: usize) -> &[Block; SECTION_SIZE] {
        self.sections
            .get(level)
            .and_then(Option::as_deref)
            .map_or(&[Block::Air; SECTION_SIZE], |blocks| &blocks[z][x])
    }

    pub(super) fn height(&self, x: usize, z: usize) -> i32 {
        for level in (0..MAX_SECTIONS_PER_COLUMN).rev() {
            if let Some(y) = self
                .blocks(level, x, z)
                .iter()
                .rposition(|block| block.is_solid())
            {
                return (level * SECTION_SIZE + y + 1) as i32;
            }
        }
        0
    }

    pub(super) fn block(&self, position: IVec3) -> Block {
        let y = position.y as usize;
        self.blocks(y / SECTION_SIZE, position.x as usize, position.z as usize)[y % SECTION_SIZE]
    }

    pub(super) fn set_block(&mut self, position: IVec3, block: Block) -> Option<Block> {
        let previous = self.block(position);
        if previous == block {
            return None;
        }

        let y = position.y as usize;
        let blocks = self.sections[y / SECTION_SIZE].get_or_insert_with(|| {
            Box::new([[[Block::Air; SECTION_SIZE]; SECTION_SIZE]; SECTION_SIZE])
        });
        blocks[position.z as usize][position.x as usize][y % SECTION_SIZE] = block;
        Some(previous)
    }
}
