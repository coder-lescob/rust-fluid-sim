#![allow(dead_code)]
#![allow(clippy::single_match)]

mod app_err;
use app_err::AppErr;
use glfw::{Action, Context, Key};

// thanks to https://gist.github.com/newvertex/dd2d60290ba98f2c1c157898abb1f1e4
fn gl_get_string<'a>(name: gl::types::GLenum) -> &'a str {
    let v = unsafe { gl::GetString(name) };
    let v: &std::ffi::CStr = unsafe { std::ffi::CStr::from_ptr(v as *const i8) };
    v.to_str().unwrap()
}

fn main() -> Result<(), AppErr> {
    // initialize glfw
    let mut glfw = glfw::init_no_callbacks()?;

    // create window with glfw
    glfw.window_hint(glfw::WindowHint::ContextVersion(3, 3));
    glfw.window_hint(glfw::WindowHint::OpenGlProfile(glfw::OpenGlProfileHint::Core));

    let (mut window, events) = 
        glfw.create_window(1280, 720, "Fluid simulation (rust edition)", glfw::WindowMode::Windowed)
        .expect("[ERROR] failed to init glfw window");

    window.make_current();
    window.set_key_polling(true);
    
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
    let (win_width, win_height) = window.get_framebuffer_size();
    unsafe { 
        gl::Viewport(0, 0, win_width, win_height);
        gl::ClearColor(0.0, 0.0, 0.0, 0.0);
    }

    while !window.should_close() {
        unsafe {
            gl::Clear(gl::COLOR_BUFFER_BIT);
        }
        
        // TODO: render stuff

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
