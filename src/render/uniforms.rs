use glam::{IVec2, Mat4};
use wgpu::{
    BindGroup, BindGroupDescriptor, BindGroupEntry, BindGroupLayout, BindGroupLayoutDescriptor,
    BindGroupLayoutEntry, BindingResource, BindingType, Buffer, BufferBinding, BufferBindingType,
    BufferSize, BufferUsages, Device, Queue, RenderPass, ShaderStages,
    util::{BufferInitDescriptor, DeviceExt},
};

use crate::chunk::{MAX_SECTIONS_PER_COLUMN, SECTION_SIZE, SectionKey, World};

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
    buffer: Buffer,
    stride: usize,
}

impl SectionOffsets {
    pub const UNIFORM_SIZE: usize = size_of::<[f32; 4]>();

    pub fn new(device: &Device, world: &World) -> Self {
        let stride = (Self::UNIFORM_SIZE as u32)
            .next_multiple_of(device.limits().min_uniform_buffer_offset_alignment)
            as usize;
        let layout = uniform_layout(
            device,
            "Chunk Section Bind Group Layout",
            Self::UNIFORM_SIZE as u64,
            true,
        );
        let column_size = stride * MAX_SECTIONS_PER_COLUMN;
        let mut data = vec![0; column_size * world.column_count()];
        for (column, slots) in data.chunks_exact_mut(column_size).enumerate() {
            Self::write_column(slots, stride, world.column_coords(column))
        }

        let buffer = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("Chunk Section Offset Buffer"),
            contents: &data,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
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
            buffer,
            stride,
        }
    }

    pub fn update_columns(&self, queue: &Queue, world: &World, columns: &[usize]) {
        if columns.is_empty() {
            return;
        }

        let column_size = self.stride * MAX_SECTIONS_PER_COLUMN;
        let mut data = vec![0; column_size];
        for &column in columns {
            Self::write_column(&mut data, self.stride, world.column_coords(column));
            queue.write_buffer(&self.buffer, (column * column_size) as u64, &data);
        }
    }

    fn write_column(data: &mut [u8], stride: usize, coords: IVec2) {
        let section_size = SECTION_SIZE as f32;
        let x = coords.x as f32 * section_size;
        let z = coords.y as f32 * section_size;

        for (level, slot) in data.chunks_exact_mut(stride).enumerate() {
            let offset = [x, level as f32 * section_size, z, 0.0];
            slot[..Self::UNIFORM_SIZE].copy_from_slice(bytemuck::bytes_of(&offset));
        }
    }

    pub fn bind(&self, pass: &mut RenderPass<'_>, section: SectionKey) {
        let index = section.column * MAX_SECTIONS_PER_COLUMN + section.level;
        pass.set_bind_group(1, &self.bind_group, &[(index * self.stride) as u32]);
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
