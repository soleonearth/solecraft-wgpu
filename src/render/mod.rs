mod mesh;
mod pipeline;
mod surface;
mod uniforms;

use std::{array, sync::Arc};

use glam::Mat4;
use winit::{dpi::PhysicalSize, window::Window};

use crate::chunk::{SectionKey, World};

use self::{
    mesh::{ColumnMeshes, SectionMeshes},
    pipeline::ChunkPipeline,
    surface::RenderSurface,
};

pub struct Renderer {
    surface: RenderSurface,
    pipeline: ChunkPipeline,
    meshes: Box<[ColumnMeshes]>,
}

impl Renderer {
    pub async fn new(
        window: Arc<Window>,
        size: PhysicalSize<u32>,
        world: &World,
        view_proj: Mat4,
    ) -> anyhow::Result<Self> {
        let surface = RenderSurface::new(window, size).await?;
        let pipeline = ChunkPipeline::new(&surface.device, surface.format(), view_proj, world);
        let meshes = upload_meshes(&surface.device, world);

        Ok(Self {
            surface,
            pipeline,
            meshes,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        self.surface.resize(size);
    }

    pub fn update_camera(&self, view_proj: Mat4) {
        self.pipeline.update_camera(&self.surface.queue, view_proj);
    }

    pub fn update_columns(&mut self, world: &World, columns: &[usize]) {
        self.pipeline
            .update_section_offsets(&self.surface.queue, world, columns);
        for &column in columns {
            self.meshes[column] = upload_column(&self.surface.device, world, column);
        }
    }

    pub fn update_sections(
        &mut self,
        world: &World,
        sections: impl IntoIterator<Item = SectionKey>,
    ) {
        for section in sections {
            self.meshes[section.column][section.level] =
                SectionMeshes::upload(&self.surface.device, world.section_mesh(section));
        }
    }

    pub fn render(&self) -> anyhow::Result<()> {
        self.surface
            .render(|pass| self.pipeline.draw(pass, &self.meshes))
    }
}

fn upload_meshes(device: &wgpu::Device, world: &World) -> Box<[ColumnMeshes]> {
    (0..world.column_count())
        .map(|column| upload_column(device, world, column))
        .collect()
}

fn upload_column(device: &wgpu::Device, world: &World, column: usize) -> ColumnMeshes {
    array::from_fn(|level| {
        SectionMeshes::upload(device, world.section_mesh(SectionKey { column, level }))
    })
}
