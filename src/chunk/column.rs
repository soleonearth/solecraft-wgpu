use crate::{
    chunk::{meshing::build_section_mesh, section::ChunkSection},
    mesh::MeshData,
};

pub struct ChunkColumn {
    pub sections: Vec<ChunkSection>,
}

impl ChunkColumn {
    pub fn new(section_count: usize) -> ChunkColumn {
        Self {
            sections: (0..section_count)
                .map(|i| ChunkSection::with_probability(1.0 / (1.3f32.powi(i as i32 + 1))))
                .collect(),
        }
    }

    pub fn section_count(&self) -> usize {
        self.sections.len()
    }

    pub fn regenerate(&mut self) {
        self.sections.fill_with(ChunkSection::new);
    }

    pub fn meshes(&self) -> impl ExactSizeIterator<Item = MeshData> + '_ {
        self.sections.iter().enumerate().map(|(index, section)| {
            let above = self.sections.get(index + 1);
            let below = index.checked_sub(1).and_then(|i| self.sections.get(i));
            let neighbors = [None, None, above, below, None, None];
            build_section_mesh(section, &neighbors)
        })
    }
}
