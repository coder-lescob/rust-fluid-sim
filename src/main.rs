#![allow(dead_code)]
#![allow(clippy::single_match)]

mod app_err;
use app_err::AppErr;
use glfw::{Action, Context, Key};

extern crate glfw;

fn main() -> Result<(), AppErr> {

    let mut glfw = glfw::init_no_callbacks()?;

    // create window with glfw
    let (mut window, events) = 
        glfw.create_window(1280, 720, "Fluid simulation (rust edition)", glfw::WindowMode::Windowed)
        .expect("failed to init glfw window");

    window.make_current();
    window.set_key_polling(true);

    while !window.should_close() {
        window.swap_buffers();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                _ => {}
            }
        }
    }
    
    Ok(())
}
