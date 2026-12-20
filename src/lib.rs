//! Module declarations, public exports, run()

mod app;
mod gpu;
mod renderer;

use winit::event_loop::EventLoop;

/// Opens a window and runs until it is closed.
pub fn run() -> anyhow::Result<()> {
    env_logger::init();

    let event_loop = EventLoop::new()?;
    let mut app = app::App::default();
    event_loop.run_app(&mut app)?;

    Ok(())
}
