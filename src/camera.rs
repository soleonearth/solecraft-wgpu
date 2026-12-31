use bytemuck::{Pod, Zeroable};
use glam::{
    Mat4, Vec2, Vec3,
    camera::rh::{proj::directx, view},
};
use winit::keyboard::KeyCode;

pub struct Camera {
    pub eye: Vec3,
    pub target: Vec3,
    pub up: Vec3,

    pub fovy: f32,
    pub aspect_ratio: f32,
    pub znear: f32,
    pub zfar: f32,
}

impl Camera {
    pub fn view_matrix(&self) -> Mat4 {
        view::look_at_mat4(self.eye, self.target, self.up)
    }

    pub fn projection_matrix(&self) -> Mat4 {
        directx::perspective(
            self.fovy.to_radians(),
            self.aspect_ratio,
            self.znear,
            self.zfar,
        )
    }

    pub fn view_projection_matrix(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }
}

#[repr(C)]
#[derive(Debug, Copy, Clone, Pod, Zeroable)]
pub struct CameraUniform {
    view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn new() -> Self {
        Self {
            view_proj: Mat4::IDENTITY.to_cols_array_2d(),
        }
    }

    pub fn update_view_proj(&mut self, camera: &Camera) {
        self.view_proj = camera.view_projection_matrix().to_cols_array_2d();
    }
}

pub struct CameraController {
    speed: f32,
    sensitivity: f32,

    yaw: f32,
    pitch: f32,

    is_forward_pressed: bool,
    is_backward_pressed: bool,
    is_left_pressed: bool,
    is_right_pressed: bool,

    is_up_pressed: bool,
    is_down_pressed: bool,

    is_sprint_pressed: bool,
}

impl CameraController {
    pub fn new(speed: f32, sensitivity: f32, camera: &Camera) -> Self {
        let forward = (camera.target - camera.eye).normalize();

        Self {
            speed,
            sensitivity,

            yaw: forward.x.atan2(-forward.z),
            pitch: forward.y.asin(),

            is_forward_pressed: false,
            is_backward_pressed: false,
            is_left_pressed: false,
            is_right_pressed: false,

            is_up_pressed: false,
            is_down_pressed: false,

            is_sprint_pressed: false,
        }
    }

    pub fn handle_key(&mut self, code: KeyCode, is_pressed: bool) -> bool {
        use KeyCode::*;
        let pressed = match code {
            KeyW | ArrowUp => &mut self.is_forward_pressed,
            KeyA | ArrowLeft => &mut self.is_left_pressed,
            KeyS | ArrowDown => &mut self.is_backward_pressed,
            KeyD | ArrowRight => &mut self.is_right_pressed,
            Space => &mut self.is_up_pressed,
            ShiftLeft | ShiftRight => &mut self.is_down_pressed,
            ControlLeft | ControlRight => &mut self.is_sprint_pressed,
            _ => return false,
        };

        *pressed = is_pressed;
        true
    }

    pub fn handle_mouse(&mut self, delta: Vec2) {
        self.yaw += delta.x * self.sensitivity;
        self.pitch -= delta.y * self.sensitivity;

        self.pitch = self.pitch.clamp(-89.0f32.to_radians(), 89f32.to_radians());
    }

    pub fn update_camera(&self, camera: &mut Camera, dt: f32) {
        let speed = if self.is_sprint_pressed {
            self.speed * 3.0
        } else {
            self.speed
        };
        let (sin_yaw, cos_yaw) = self.yaw.sin_cos();
        let (sin_pitch, cos_pitch) = self.pitch.sin_cos();

        let forward = Vec3::new(sin_yaw * cos_pitch, sin_pitch, -cos_yaw * cos_pitch);

        let right = forward.cross(camera.up).normalize();

        let mut movement = Vec3::ZERO;

        if self.is_forward_pressed {
            movement += forward;
        }
        if self.is_backward_pressed {
            movement -= forward;
        }
        if self.is_right_pressed {
            movement += right;
        }
        if self.is_left_pressed {
            movement -= right;
        }
        if self.is_up_pressed {
            movement += camera.up;
        }
        if self.is_down_pressed {
            movement -= camera.up;
        }

        if movement != Vec3::ZERO {
            camera.eye += movement.normalize() * speed * dt;
        }

        camera.target = camera.eye + forward;
    }
}
