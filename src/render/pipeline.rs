use glam::Mat4;
use wgpu::{
    BlendState, ColorTargetState, ColorWrites, CompareFunction, DepthStencilState, Device, Face,
    FragmentState, PipelineLayoutDescriptor, PrimitiveState, Queue, RenderPass, RenderPipeline,
    RenderPipelineDescriptor, ShaderModuleDescriptor, ShaderSource, StencilFaceState,
    StencilOperation, StencilState, TextureFormat, VertexState,
};

use crate::chunk::{SectionKey, World};

use super::{
    mesh::{ColumnMeshes, VERTEX_LAYOUT},
    surface::DEPTH_FORMAT,
    uniforms::{CameraUniform, SectionOffsets},
};

pub(super) struct ChunkPipeline {
    opaque: RenderPipeline,
    water_depth: RenderPipeline,
    water: RenderPipeline,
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
        let create_pipeline =
            |label, blend, write_mask, cull_mode, depth_write_enabled, depth_compare, stencil| {
                device.create_render_pipeline(&RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(&layout),
                    vertex: VertexState {
                        module: &shader,
                        entry_point: Some("vs_main"),
                        compilation_options: Default::default(),
                        buffers: &[Some(VERTEX_LAYOUT)],
                    },
                    primitive: PrimitiveState {
                        cull_mode,
                        ..Default::default()
                    },
                    depth_stencil: Some(DepthStencilState {
                        format: DEPTH_FORMAT,
                        depth_write_enabled: Some(depth_write_enabled),
                        depth_compare: Some(depth_compare),
                        stencil,
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: Some(FragmentState {
                        module: &shader,
                        entry_point: Some("fs_main"),
                        compilation_options: Default::default(),
                        targets: &[Some(ColorTargetState {
                            format,
                            blend,
                            write_mask,
                        })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            };

        let water_stencil = |compare, pass_op| {
            let face = StencilFaceState {
                compare,
                pass_op,
                ..Default::default()
            };
            StencilState {
                front: face,
                back: face,
                read_mask: 1,
                write_mask: 1,
            }
        };

        Self {
            opaque: create_pipeline(
                "Opaque Chunk Pipeline",
                None,
                ColorWrites::ALL,
                Some(Face::Back),
                true,
                CompareFunction::Less,
                StencilState::default(),
            ),
            water_depth: create_pipeline(
                "Water Depth Pipeline",
                None,
                ColorWrites::empty(),
                None,
                true,
                CompareFunction::Less,
                water_stencil(CompareFunction::Always, StencilOperation::Replace),
            ),
            water: create_pipeline(
                "Water Pipeline",
                Some(BlendState::ALPHA_BLENDING),
                ColorWrites::ALL,
                None,
                false,
                CompareFunction::Equal,
                water_stencil(CompareFunction::Equal, StencilOperation::Zero),
            ),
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
        pass.set_stencil_reference(1);
        for (pipeline, water) in [
            (&self.opaque, false),
            (&self.water_depth, true),
            (&self.water, true),
        ] {
            pass.set_pipeline(pipeline);
            pass.set_bind_group(0, &self.camera.bind_group, &[]);

            for (column, sections) in meshes.iter().enumerate() {
                for (level, section) in sections.iter().enumerate() {
                    let mesh = if water {
                        &section.water
                    } else {
                        &section.opaque
                    };
                    if let Some(mesh) = mesh {
                        self.section_offsets
                            .bind(pass, SectionKey { column, level });
                        mesh.draw(pass);
                    }
                }
            }
        }
    }
}
