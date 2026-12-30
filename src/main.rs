#![allow(dead_code)]
#![allow(clippy::single_match)]

mod particle_renderer;
mod shader;
mod vertex;
use anyhow::Result;
use glfw::{Action, Context, Key};
use rand::RngExt;

use crate::{particle_renderer::{DISPLAY_SCALE, ParticleRenderer}, vertex::Vertex};

const SIM_PARTICLE_COUNT: usize = 100000;

// thanks to https://gist.github.com/newvertex/dd2d60290ba98f2c1c157898abb1f1e4
fn gl_get_string<'a>(name: gl::types::GLenum) -> &'a str {
    let v = unsafe { gl::GetString(name) };
    let v: &std::ffi::CStr = unsafe { std::ffi::CStr::from_ptr(v as *const i8) };
    v.to_str().unwrap()
}

fn main() -> Result<()> {
    // initialize glfw
    let mut glfw = glfw::init_no_callbacks()?;

    // create window with glfw
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));

    let (mut window, events) = glfw.with_primary_monitor(|glfw, m| {
        glfw.create_window(1280, 720, "Fluid simulation (rust edition)", m.map_or(glfw::WindowMode::Windowed, |m| glfw::WindowMode::FullScreen(m)) )
    })
        .expect("[ERROR] failed to init glfw window");

    window.make_current();
    window.set_key_polling(true);
    window.set_framebuffer_size_polling(true);
    
    // initialize opengl
    gl::load_with(
        |s|
        window.get_proc_address(s)
            .expect("[ERROR] unable to load opengl with glfw") 
        as *const _
    );
    
    println!("[INFO] GLFW initialized.");
    println!("[INFO] OpenGL initialized.");
    println!("[INFO] OpenGL version: {}", gl_get_string(gl::VERSION));
    println!("[INFO] GLSL version: {}", gl_get_string(gl::SHADING_LANGUAGE_VERSION));

    // get the size of the frame buffer
    let (mut win_width, mut win_height) = window.get_framebuffer_size();
    unsafe { 
        gl::Viewport(0, 0, win_width, win_height);
        gl::ClearColor(0.0, 0.0, 0.0, 0.0);
    }

    println!("[INFO] Viewport {win_width}x{win_height}");

    let particle_renderer = ParticleRenderer::<{SIM_PARTICLE_COUNT}>::new()?;
    
    let mut rng = rand::rng();
    let mut particles: [Vertex; SIM_PARTICLE_COUNT] = [Vertex::default(); SIM_PARTICLE_COUNT];
    for particle in particles.iter_mut() {
        particle.x = (rng.random_range(0..win_width) - win_width / 2) as f32 * DISPLAY_SCALE * 2.0;
        particle.y = (rng.random_range(0..win_height) - win_height / 2) as f32 * DISPLAY_SCALE * 2.0;
    }
    
    while !window.should_close() {
        unsafe {
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
        
        particle_renderer.render(&particles, (win_width as f32, win_height as f32));

        window.swap_buffers();

        glfw.poll_events();
        for (_, event) in glfw::flush_messages(&events) {
            match event {
                glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                    window.set_should_close(true);
                }
                glfw::WindowEvent::FramebufferSize(w, h) => {
                    win_width  = w;
                    win_height = h;

                    // resized window
                    unsafe { gl::Viewport(0, 0, win_width, win_height);}

                    println!("[INFO] Viewport resized to {win_width}x{win_height}");
                }
                _ => {}
            }
        }
    }
    
    Ok(())
}
