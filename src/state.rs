use std::sync::Arc;

use glam::{IVec2, Vec2, Vec3, Vec3Swizzles};
use winit::{dpi::PhysicalSize, keyboard::KeyCode, window::Window};

use crate::{
    camera::{Camera, CameraController},
    chunk::{Block, COLUMN_HEIGHT, SEA_LEVEL, SECTION_SIZE, World},
    render::Renderer,
};

const WORLD_RADIUS: u32 = 32;
const WORLD_SEED: u64 = 42;
const CAMERA_CLEARANCE: f32 = 3.0;
const BLOCK_EDIT_REACH: f32 = 8.0;

pub struct State {
    pub window: Arc<Window>,
    world: World,
    camera: Camera,
    camera_controller: CameraController,
    renderer: Renderer,
}

impl State {
    pub async fn new(window: Arc<Window>) -> anyhow::Result<Self> {
        let size = window.inner_size();

        let world = World::new(WORLD_RADIUS, WORLD_SEED);
        let world_height = COLUMN_HEIGHT as f32;
        let world_width = world.width_blocks() as f32;
        let spawn_block = IVec2::splat(SECTION_SIZE as i32 / 2);
        let surface_y = world.height_at(spawn_block).unwrap_or(0).max(SEA_LEVEL) as f32;
        let eye = Vec3::new(
            spawn_block.x as f32 + 0.5,
            surface_y + CAMERA_CLEARANCE,
            spawn_block.y as f32 + 0.5,
        );

        let camera = Camera {
            eye,
            target: eye + Vec3::new(-1.0, -0.2, -1.0),
            up: Vec3::Y,
            aspect_ratio: size.width.max(1) as f32 / size.height.max(1) as f32,
            fovy: 45.0,
            znear: 0.1,
            zfar: world_width.max(world_height) * 3.0,
        };

        let camera_controller = CameraController::new(20.0, 0.002, &camera);

        let renderer = Renderer::new(
            window.clone(),
            size,
            &world,
            camera.view_projection_matrix(),
        )
        .await?;

        Ok(Self {
            window,
            world,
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
    }

    pub fn handle_mouse(&mut self, delta: Vec2) {
        self.camera_controller.handle_mouse(delta);
    }

    pub fn edit_block(&mut self, place: bool) {
        let direction = self.camera.target - self.camera.eye;
        let Some((hit, adjacent)) =
            self.world
                .raycast(self.camera.eye, direction, BLOCK_EDIT_REACH)
        else {
            return;
        };
        let position = if place { adjacent } else { Some(hit) };

        if let Some(position) = position {
            let block = if place { Block::Dirt } else { Block::Air };
            let sections = self.world.set_block(position, block);
            self.renderer.update_sections(&self.world, sections);
        }
    }

    pub fn update(&mut self, dt: f32) {
        self.camera_controller.update_camera(&mut self.camera, dt);
        let eye = self.camera.eye;
        let block_xz = eye.xz().floor().as_ivec2();
        let changed = self.world.recenter(block_xz);
        self.renderer.update_columns(&self.world, &changed);
        self.renderer
            .update_camera(self.camera.view_projection_matrix());
    }

    pub fn render(&mut self) -> anyhow::Result<()> {
        self.window.request_redraw();
        self.renderer.render()
    }
}
