use std::sync::Arc;

#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

use glam::Vec2;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::{DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton, WindowEvent},
    event_loop::ActiveEventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{CursorGrabMode, Window, WindowId},
};

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

use crate::state::State;

pub struct App {
    #[cfg(target_arch = "wasm32")]
    proxy: Option<winit::event_loop::EventLoopProxy<State>>,
    state: Option<State>,
    pending_resize: Option<PhysicalSize<u32>>,
    last_time: Instant,
    mouse_locked: bool,
}

impl App {
    pub fn new(
        #[cfg(target_arch = "wasm32")] event_loop: &winit::event_loop::EventLoop<State>,
    ) -> Self {
        #[cfg(target_arch = "wasm32")]
        let proxy = Some(event_loop.create_proxy());
        Self {
            state: None,
            #[cfg(target_arch = "wasm32")]
            proxy,
            pending_resize: None,
            last_time: Instant::now(),
            mouse_locked: false,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn is_mouse_locked_web(window: &Window) -> bool {
        use winit::platform::web::WindowExtWebSys;

        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| {
                let element = d.pointer_lock_element()?;
                let canvas = window.canvas()?;

                Some(element.is_same_node(Some(canvas.as_ref())))
            })
            .unwrap_or(false)
    }
}

impl ApplicationHandler<State> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        #[allow(unused_mut)]
        let mut window_attributes = Window::default_attributes();

        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            use winit::platform::web::WindowAttributesExtWebSys;

            const CANVAS_ID: &str = "solecraft-canvas";

            let window = wgpu::web_sys::window().unwrap_throw();
            let document = window.document().unwrap_throw();
            let canvas = document.get_element_by_id(CANVAS_ID).unwrap_throw();
            let html_canvas_element = canvas.unchecked_into();
            window_attributes = window_attributes.with_canvas(Some(html_canvas_element));
        }

        let window = Arc::new(event_loop.create_window(window_attributes).unwrap());

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state =
                Some(pollster::block_on(State::new(window)).expect("Failed to create canvas"))
        }

        #[cfg(target_arch = "wasm32")]
        {
            if let Some(proxy) = self.proxy.take() {
                wasm_bindgen_futures::spawn_local(async move {
                    assert!(
                        proxy
                            .send_event(State::new(window).await.expect("Failed to create canvas"))
                            .is_ok()
                    );
                });
            }
        }
    }

    #[allow(unused_mut)]
    fn user_event(&mut self, _event_loop: &ActiveEventLoop, mut event: State) {
        #[cfg(target_arch = "wasm32")]
        {
            event.window.request_redraw();
            event.resize(event.window.inner_size());
        }
        self.state = Some(event);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        event: WindowEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                self.pending_resize = Some(size);
                state.window.request_redraw();
            }
            WindowEvent::RedrawRequested => {
                #[cfg(target_arch = "wasm32")]
                {
                    let locked = Self::is_mouse_locked_web(&state.window);

                    self.mouse_locked = locked;
                    state.window.set_cursor_visible(!locked);
                }

                if let Some(size) = self.pending_resize.take() {
                    state.resize(size);
                }
                let now = Instant::now();
                let dt = now.duration_since(self.last_time).as_secs_f32();
                self.last_time = now;
                state.update(dt);
                if let Err(e) = state.render() {
                    tracing::error!(?e);
                    event_loop.exit();
                }
            }
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state: key_state,
                        ..
                    },
                ..
            } => {
                if code == KeyCode::Escape && key_state.is_pressed() {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        if self.mouse_locked {
                            let _ = state.window.set_cursor_grab(CursorGrabMode::None);
                            state.window.set_cursor_visible(true);
                        } else {
                            event_loop.exit();
                        }
                    }

                    self.mouse_locked = false;
                    return;
                }
                state.handle_key(code, key_state.is_pressed());
            }
            WindowEvent::Focused(focused) => {
                if !focused {
                    self.mouse_locked = false;
                    #[cfg(not(target_arch = "wasm32"))]
                    let _ = state.window.set_cursor_grab(CursorGrabMode::None);
                    state.window.set_cursor_visible(true);
                } else if cfg!(not(target_arch = "wasm32"))
                    && !self.mouse_locked
                    && state.window.set_cursor_grab(CursorGrabMode::Locked).is_ok()
                {
                    state.window.set_cursor_visible(false);
                    self.mouse_locked = true;
                }
            }

            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } if !self.mouse_locked => {
                let _ = state.window.set_cursor_grab(CursorGrabMode::Locked);
                #[cfg(not(target_arch = "wasm32"))]
                state.window.set_cursor_visible(false);
                self.mouse_locked = true;
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: button @ (MouseButton::Left | MouseButton::Right),
                ..
            } if self.mouse_locked => {
                state.edit_block(button == MouseButton::Right);
            }
            _ => {}
        };
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: DeviceId,
        event: DeviceEvent,
    ) {
        let Some(state) = self.state.as_mut() else {
            return;
        };

        #[cfg(target_arch = "wasm32")]
        {
            self.mouse_locked = Self::is_mouse_locked_web(&state.window);
        }

        if !self.mouse_locked {
            return;
        }

        if let DeviceEvent::MouseMotion { delta } = event {
            state.handle_mouse(Vec2::new(delta.0 as f32, delta.1 as f32));
        }
    }
}
