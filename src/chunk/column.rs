use wgpu::Device;

use crate::{chunk::ChunkSection, mesh::Mesh};

pub struct SectionWithMeta {
    pub section: ChunkSection,
    pub mesh: Option<Mesh>,
    pub is_dirty: bool,
}

pub struct ChunkColumn {
    pub sections: Vec<SectionWithMeta>,
}

impl ChunkColumn {
    pub fn new() -> ChunkColumn {
        Self {
            sections: (0..16)
                .map(|i| SectionWithMeta {
                    section: ChunkSection::with_probability(1.0 / (1.3f32.powi(i + 1))),
                    mesh: None,
                    is_dirty: true,
                })
                .collect(),
        }
    }

    pub fn mesh(&mut self, device: &Device) -> Vec<&Mesh> {
        for i in 0..self.sections.len() {
            if self.sections[i].mesh.is_none() || self.sections[i].is_dirty {
                let neighbor_sections = [
                    None,
                    None,
                    if i == self.sections.len() - 1 {
                        None
                    } else {
                        Some(&self.sections[i + 1].section)
                    },
                    if i == 0 {
                        None
                    } else {
                        Some(&self.sections[i - 1].section)
                    },
                    None,
                    None,
                ];
                let mesh = self.sections[i].section.mesh(device, neighbor_sections);
                let section = &mut self.sections[i];
                section.is_dirty = false;
                section.mesh = Some(mesh);
            };
        }

        self.sections
            .iter()
            .map(|section| section.mesh.as_ref().unwrap())
            .collect()
    }
}
