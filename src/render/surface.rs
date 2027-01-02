use std::sync::Arc;

use wgpu::{
    Backends, Color, CommandEncoderDescriptor, CurrentSurfaceTexture, Device, DeviceDescriptor,
    ExperimentalFeatures, Extent3d, Features, Instance, InstanceDescriptor, Limits, LoadOp,
    Operations, Queue, RenderPass, RenderPassColorAttachment, RenderPassDepthStencilAttachment,
    RenderPassDescriptor, RequestAdapterOptions, StoreOp, Surface, SurfaceColorSpace,
    SurfaceConfiguration, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
    TextureView, TextureViewDescriptor, Trace,
};
use winit::{dpi::PhysicalSize, window::Window};

pub(super) const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth24PlusStencil8;
const MAX_SURFACE_SIZE: u32 = 2048;

pub(super) struct RenderSurface {
    surface: Surface<'static>,
    pub device: Device,
    pub queue: Queue,
    config: SurfaceConfiguration,
    depth_view: Option<TextureView>,
}

impl RenderSurface {
    pub async fn new(window: Arc<Window>, size: PhysicalSize<u32>) -> anyhow::Result<Self> {
        let instance = Instance::new(InstanceDescriptor {
            backends: if cfg!(target_arch = "wasm32") {
                Backends::GL
            } else {
                Backends::PRIMARY
            },
            flags: Default::default(),
            memory_budget_thresholds: Default::default(),
            backend_options: Default::default(),
            display: None,
        });

        let surface = instance.create_surface(window)?;
        let adapter = instance
            .request_adapter(&RequestAdapterOptions {
                compatible_surface: Some(&surface),
                apply_limit_buckets: true,
                ..Default::default()
            })
            .await?;

        let (device, queue) = adapter
            .request_device(&DeviceDescriptor {
                label: None,
                required_features: Features::empty(),
                experimental_features: ExperimentalFeatures::disabled(),
                required_limits: if cfg!(target_arch = "wasm32") {
                    Limits::downlevel_webgl2_defaults()
                } else {
                    Limits::defaults()
                },
                memory_hints: Default::default(),
                trace: Trace::Off,
                default_queue: Default::default(),
            })
            .await?;

        let capabilities = surface.get_capabilities(&adapter);
        let format = capabilities
            .formats
            .iter()
            .find(|format| format.has_srgb_suffix())
            .copied()
            .unwrap_or(capabilities.formats[0]);

        let config = SurfaceConfiguration {
            usage: TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width,
            height: size.height,
            present_mode: capabilities.present_modes[0],
            alpha_mode: capabilities.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
            color_space: SurfaceColorSpace::Auto,
        };

        let mut target = Self {
            surface,
            device,
            queue,
            config,
            depth_view: None,
        };
        target.resize(size);

        Ok(target)
    }

    pub fn format(&self) -> TextureFormat {
        self.config.format
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        let width = size.width.min(MAX_SURFACE_SIZE);
        let height = size.height.min(MAX_SURFACE_SIZE);

        if self.depth_view.is_some() && (self.config.width, self.config.height) == (width, height) {
            return;
        }

        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);

        let depth_texture = self.device.create_texture(&TextureDescriptor {
            label: Some("Depth Texture"),
            size: Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        self.depth_view = Some(depth_texture.create_view(&TextureViewDescriptor::default()));
    }

    pub fn render(&self, draw: impl FnOnce(&mut RenderPass<'_>)) -> anyhow::Result<()> {
        let Some(depth_view) = &self.depth_view else {
            return Ok(());
        };

        let output = {
            use CurrentSurfaceTexture::*;
            match self.surface.get_current_texture() {
                Success(texture) | Suboptimal(texture) => texture,
                Timeout | Occluded | Validation => return Ok(()),
                Outdated => {
                    self.surface.configure(&self.device, &self.config);
                    return Ok(());
                }
                Lost => anyhow::bail!("Lost device"),
            }
        };

        let view = output
            .texture
            .create_view(&TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&CommandEncoderDescriptor {
                label: Some("Render Encoder"),
            });

        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                label: Some("Render Pass"),
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
                    view: depth_view,
                    depth_ops: Some(Operations {
                        load: LoadOp::Clear(1.0),
                        store: StoreOp::Store,
                    }),
                    stencil_ops: Some(Operations {
                        load: LoadOp::Clear(0),
                        store: StoreOp::Discard,
                    }),
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
                multiview_mask: None,
            });

            draw(&mut pass);
        }

        self.queue.submit([encoder.finish()]);
        self.queue.present(output);

        Ok(())
    }
}
