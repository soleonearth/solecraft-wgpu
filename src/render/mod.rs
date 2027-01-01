mod mesh;
mod pipeline;
mod surface;
mod uniforms;

use std::sync::Arc;

use glam::Mat4;
use winit::{dpi::PhysicalSize, window::Window};

use crate::chunk::ChunkColumn;

use self::{mesh::Mesh, pipeline::ChunkPipeline, surface::RenderSurface};

pub struct Renderer {
    surface: RenderSurface,
    pipeline: ChunkPipeline,
    meshes: Vec<Option<Mesh>>,
}

impl Renderer {
    pub async fn new(
        window: Arc<Window>,
        size: PhysicalSize<u32>,
        column: &ChunkColumn,
        view_proj: Mat4,
    ) -> anyhow::Result<Self> {
        let surface = RenderSurface::new(window, size).await?;
        let pipeline = ChunkPipeline::new(
            &surface.device,
            surface.format(),
            view_proj,
            column.section_count(),
        );
        let meshes = upload_meshes(&surface.device, column);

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

    pub fn rebuild_chunk(&mut self, column: &ChunkColumn) {
        if column.section_count() != self.meshes.len() {
            self.pipeline
                .resize_sections(&self.surface.device, column.section_count());
        }
        self.meshes = upload_meshes(&self.surface.device, column);
    }

    pub fn render(&self) -> anyhow::Result<()> {
        self.surface
            .render(|pass| self.pipeline.draw(pass, &self.meshes))
    }
}

fn upload_meshes(device: &wgpu::Device, column: &ChunkColumn) -> Vec<Option<Mesh>> {
    column
        .meshes()
        .map(|data| Mesh::upload(device, data))
        .collect()
}
