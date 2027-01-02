use glam::Mat4;
use wgpu::{
    BlendState, ColorTargetState, ColorWrites, CompareFunction, DepthStencilState, Device, Face,
    FragmentState, PipelineLayoutDescriptor, PrimitiveState, Queue, RenderPass, RenderPipeline,
    RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource, TextureFormat, VertexState,
};

use crate::chunk::{SectionKey, World};

use super::{
    mesh::{ColumnMeshes, VERTEX_LAYOUT},
    surface::DEPTH_FORMAT,
    uniforms::{CameraUniform, SectionOffsets},
};

pub(super) struct ChunkPipeline {
    pipeline: RenderPipeline,
    camera: CameraUniform,
    section_offsets: SectionOffsets,
}

impl ChunkPipeline {
    pub fn new(device: &Device, format: TextureFormat, view_proj: Mat4, world: &World) -> Self {
        let camera = CameraUniform::new(device, view_proj);
        let section_offsets = SectionOffsets::new(device, world);

        let shader = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Chunk Shader"),
            source: ShaderSource::Wgsl(include_str!("chunk.wgsl").into()),
        });

        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: Some("Chunk Pipeline Layout"),
            bind_group_layouts: &[Some(&camera.layout), Some(&section_offsets.layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Chunk Pipeline"),
            layout: Some(&layout),
            vertex: VertexState {
                module: &shader,
                entry_point: Some("vs_main"),
                buffers: &[Some(VERTEX_LAYOUT)],
                compilation_options: Default::default(),
            },
            fragment: Some(FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(ColorTargetState {
                    format,
                    blend: Some(BlendState::REPLACE),
                    write_mask: ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: PrimitiveState {
                cull_mode: Some(Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        Self {
            pipeline,
            camera,
            section_offsets,
        }
    }

    pub fn update_camera(&self, queue: &Queue, view_proj: Mat4) {
        self.camera.update(queue, view_proj);
    }

    pub fn update_section_offsets(&self, queue: &Queue, world: &World, columns: &[usize]) {
        self.section_offsets.update_columns(queue, world, columns);
    }

    pub fn draw(&self, pass: &mut RenderPass<'_>, meshes: &[ColumnMeshes]) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.camera.bind_group, &[]);

        for (column, sections) in meshes.iter().enumerate() {
            for (level, section) in sections.iter().enumerate() {
                if let Some(mesh) = section {
                    self.section_offsets
                        .bind(pass, SectionKey { column, level });
                    mesh.draw(pass);
                }
            }
        }
    }
}
