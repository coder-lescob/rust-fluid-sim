#![allow(dead_code)]
#![allow(clippy::single_match)]

mod particle_renderer;
mod shader;
mod vec2;
mod fluid;
mod renderer;

use anyhow::Result;
use glfw::{Action, Key};

use crate::{fluid::Fluid, particle_renderer::ParticleRenderer, renderer::Renderer};

const SIM_PARTICLE_COUNT: usize = 1_000;

fn main() -> Result<()> {

    let rendering_thread = std::thread::spawn(|| {
        let mut renderer = Renderer::new().unwrap();
        unsafe { 
            gl::Viewport(0, 0, renderer.win_size.0, renderer.win_size.1);
            gl::ClearColor(0.0, 0.0, 0.0, 0.0);
        }

        let particle_renderer = ParticleRenderer::<{SIM_PARTICLE_COUNT}>::new().unwrap();
        let mut fluid = Fluid::<{SIM_PARTICLE_COUNT}>::new( 0.3, 1, 1.0, 1.0); 
        
        renderer.renderer_loop(
        |(win_width, win_height)| {
                // simulation:
                fluid.simulate();

                unsafe {
                    gl::Clear(gl::COLOR_BUFFER_BIT);
                }
                
                particle_renderer.render(fluid.get_vertices(), (win_width as f32, win_height as f32));
                Ok(())
            }, 
        |event, window| {
                    match event {
                        glfw::WindowEvent::Key(Key::Escape, _, Action::Press, _) => {
                            window.set_should_close(true);
                        }
                        _ => ()
                    }
                Ok(())
            }
        ).unwrap();
    });

    rendering_thread.join().expect("ERROR: could not join rendering thread");
    Ok(())
}
