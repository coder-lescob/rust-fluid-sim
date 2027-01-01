use glfw::{Context, Glfw, GlfwReceiver, PWindow};
use anyhow::Result;

#[derive(Debug)]
pub struct Renderer {
    glfw: Glfw,
    window: PWindow,
    events: GlfwReceiver<(f64, glfw::WindowEvent)>,

    pub win_size: (i32, i32),
}

// thanks to https://gist.github.com/newvertex/dd2d60290ba98f2c1c157898abb1f1e4
fn gl_get_string<'a>(name: gl::types::GLenum) -> &'a str {
    let v = unsafe { gl::GetString(name) };
    let v: &std::ffi::CStr = unsafe { std::ffi::CStr::from_ptr(v as *const i8) };
    v.to_str().unwrap()
}

impl Renderer {
    pub fn new() -> Result<Self> {
        let (glfw, window, events) = Self::init_glfw_window()?;
        let win_size = window.get_framebuffer_size();
        let mut renderer = Self { 
            glfw,
            window,
            events,
            win_size,
        };
        renderer.init_opengl()?;
        Ok(renderer)
    }
    
    #[allow(clippy::complexity)]
    fn init_glfw_window() -> Result<(Glfw, PWindow, GlfwReceiver<(f64, glfw::WindowEvent)>)> {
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

        println!("[INFO] GLFW initialized.");

        Ok((glfw, window, events))
    }

    fn init_opengl(&mut self) -> Result<()> {
        // initialize opengl
        gl::load_with(
            |s|
            self.window.get_proc_address(s)
                .expect("[ERROR] unable to load opengl with glfw") 
            as *const _
        );
        
        println!("[INFO] OpenGL loaded.");
        println!("[INFO] OpenGL version: {}", gl_get_string(gl::VERSION));
        println!("[INFO] GLSL version: {}", gl_get_string(gl::SHADING_LANGUAGE_VERSION));
        Ok(())
    }

    pub fn renderer_loop<FR, FE>(&mut self, mut rendering: FR, mut events: FE) -> Result<()>
    where FR: FnMut((i32, i32)) -> Result<()>, FE: FnMut(glfw::WindowEvent, &mut glfw::PWindow) -> Result<()> {
        while !self.window.should_close() {
            rendering(self.win_size)?;
            self.window.swap_buffers();

            self.glfw.poll_events();
            for (_, event) in glfw::flush_messages(&self.events) {
                match event {
                    glfw::WindowEvent::FramebufferSize(w, h) => {
                        self.win_size  = (w, h);

                        // resized window
                        unsafe { gl::Viewport(0, 0, self.win_size.0, self.win_size.1);}

                        println!("[INFO] Viewport resized to {}x{}", self.win_size.0, self.win_size.1);
                    }
                    event => events(event, &mut self.window)?,
                }
            }
        }
        Ok(())
    }
}
