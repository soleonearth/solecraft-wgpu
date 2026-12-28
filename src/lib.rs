mod app;

use tracing_subscriber::{EnvFilter, FmtSubscriber};
use winit::event_loop::EventLoop;

use crate::app::App;

pub fn run() {
    let subscriber = FmtSubscriber::builder()
        .with_env_filter(EnvFilter::from_default_env())
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let event_loop = EventLoop::with_user_event().build().unwrap();

    let mut app = App::new();
    event_loop.run_app(&mut app).unwrap();
}
