use glam::Mat4;
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, Buffer, BufferBinding, BufferBindingType,
    BufferSize, BufferUsages, Device, Queue, RenderPass, ShaderStages,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::chunk::{MAX_SECTIONS_PER_COLUMN, SECTION_SIZE};

pub(super) struct CameraUniform {
    pub layout: BindGroupLayout,
    pub bind_group: BindGroup,
    buffer: Buffer,
}

impl CameraUniform {
    pub fn new(device: &Device, view_proj: Mat4) -> Self {
        let matrix = view_proj.to_cols_array_2d();
        let layout = uniform_layout(
            device,
            "Camera Bind Group Layout",
            size_of::<[[f32; 4]; 4]>() as u64,
            false,
        );
        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Camera Buffer"),
            contents: bytemuck::bytes_of(&matrix),
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        });
        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Camera Bind Group"),
            layout: &layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: buffer.as_entire_binding(),
            }],
        });

        Self {
            layout,
            bind_group,
            buffer,
        }
    }

    pub fn update(&self, queue: &Queue, view_proj: Mat4) {
        queue.write_buffer(
            &self.buffer,
            0,
            bytemuck::bytes_of(&view_proj.to_cols_array_2d()),
        );
    }
}

pub(super) struct SectionOffsets {
    pub layout: BindGroupLayout,
    bind_group: BindGroup,
    stride: u32,
}

impl SectionOffsets {
    pub const UNIFORM_SIZE: usize = size_of::<[f32; 4]>();

    pub fn new(device: &Device) -> Self {
        let stride = (Self::UNIFORM_SIZE as u32)
            .next_multiple_of(device.limits().min_uniform_buffer_offset_alignment);
        let layout = uniform_layout(
            device,
            "Chunk Section Bind Group Layout",
            Self::UNIFORM_SIZE as u64,
            true,
        );
        let mut data = vec![0; stride as usize * MAX_SECTIONS_PER_COLUMN];
        for (index, slot) in data.chunks_exact_mut(stride as usize).enumerate() {
            let offset = [0.0, index as f32 * SECTION_SIZE as f32, 0.0, 0.0];
            slot[..Self::UNIFORM_SIZE].copy_from_slice(bytemuck::bytes_of(&offset));
        }

        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Section Offset Buffer"),
            contents: &data,
            usage: BufferUsages::UNIFORM,
        });
        let bind_group = device.create_bind_group(&BindGroupDescriptor {
            label: Some("Chunk Section Bind Group"),
            layout: &layout,
            entries: &[BindGroupEntry {
                binding: 0,
                resource: BindingResource::Buffer(BufferBinding {
                    buffer: &buffer,
                    offset: 0,
                    size: BufferSize::new(Self::UNIFORM_SIZE as u64),
                }),
            }],
        });

        Self {
            layout,
            bind_group,
            stride,
        }
    }

    pub fn bind(&self, pass: &mut RenderPass<'_>, section_index: usize) {
        pass.set_bind_group(1, &self.bind_group, &[section_index as u32 * self.stride]);
    }
}

fn uniform_layout(device: &Device, label: &str, size: u64, dynamic: bool) -> BindGroupLayout {
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some(label),
        entries: &[BindGroupLayoutEntry {
            binding: 0,
            visibility: ShaderStages::VERTEX,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: dynamic,
                min_binding_size: BufferSize::new(size),
            },
            count: None,
        }],
    })
}
