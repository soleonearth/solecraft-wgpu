use std::sync::Arc;

use glam::{Vec2, Vec3};
use winit::{dpi::PhysicalSize, keyboard::KeyCode, window::Window};

use crate::{
    camera::{Camera, CameraController},
    chunk::{ChunkColumn, SECTION_SIZE},
    render::Renderer,
};

pub struct State {
    pub window: Arc<Window>,
    chunk: ChunkColumn,
    camera: Camera,
    camera_controller: CameraController,
    renderer: Renderer,
}

impl State {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();

        let chunk = ChunkColumn::new(16);
        let section_size = SECTION_SIZE as f32;
        let chunk_height = chunk.sections.len() as f32 * section_size;
        let chunk_center = Vec3::new(section_size / 2.0, chunk_height / 2.0, section_size / 2.0);

        let camera = Camera {
            eye: chunk_center + Vec3::new(chunk_height, 0.0, chunk_height),
            target: chunk_center,
            up: Vec3::Y,
            aspect_ratio: size.width as f32 / size.height as f32,
            fovy: 45.0,
            znear: 0.1,
            zfar: chunk_height * 3.0,
        };

        let camera_controller = CameraController::new(20.0, 0.002, &camera);

        let renderer = Renderer::new(
            window.clone(),
            size,
            &chunk,
            camera.view_projection_matrix(),
        )
        .await?;

        Ok(Self {
            window,
            chunk,
            camera,
            camera_controller,
            renderer,
        })
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        if size.width == 0 || size.height == 0 {
            return;
        }

        self.renderer.resize(size);
        self.camera.aspect_ratio = size.width as f32 / size.height as f32;
        self.renderer
            .update_camera(self.camera.view_projection_matrix());
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) {
        self.camera_controller.handle_key(code, is_pressed);

        if code == KeyCode::KeyR && is_pressed {
            self.chunk.regenerate();
            self.renderer.rebuild_chunk(&self.chunk);
        }
    }

    pub fn handle_mouse(&mut self, delta: Vec2) {
        self.camera_controller.handle_mouse(delta);
    }

    pub fn update(&mut self, dt: f32) {
        self.camera_controller.update_camera(&mut self.camera, dt);
        self.renderer
            .update_camera(self.camera.view_projection_matrix());
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.window.request_redraw();
        self.renderer.render()
    }
}
