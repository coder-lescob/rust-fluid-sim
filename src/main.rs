#![allow(dead_code)]
#![allow(clippy::single_match)]

mod particle_renderer;
mod shader;
mod vec2;
mod fluid;
mod renderer;

use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;
use glfw::{Action, Key};
use triple_buffer::{triple_buffer};

use crate::{fluid::Fluid, particle_renderer::ParticleRenderer, renderer::Renderer, vec2::Vec2};

const SIM_PARTICLE_COUNT: usize = 1_000;
static STOP: AtomicBool = AtomicBool::new(false);

fn main() -> Result<()> {
    // create a triple buffer
    let (mut in_buf, mut out_buf) = triple_buffer(&Box::new([Vec2::new(0.0, 0.0); SIM_PARTICLE_COUNT]));

    let rendering_thread = std::thread::spawn(move || {
        let mut renderer = Renderer::new().unwrap();
        unsafe { 
            gl::Viewport(0, 0, renderer.win_size.0, renderer.win_size.1);
            gl::ClearColor(0.0, 0.0, 0.0, 0.0);
        }

        let particle_renderer = ParticleRenderer::<{SIM_PARTICLE_COUNT}>::new().unwrap();
 
        renderer.renderer_loop(
        |(win_width, win_height)| {
                unsafe {
                    gl::Clear(gl::COLOR_BUFFER_BIT);
                }
                {
                    let output = out_buf.read();
                    particle_renderer.render(output, (win_width as f32, win_height as f32));
                }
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

        // set the STOP flag to true
        STOP.store(true, Ordering::Relaxed);
    });

    let sim_thread = std::thread::spawn(move || {
        // create a fluid
        let mut fluid = Fluid::<{SIM_PARTICLE_COUNT}>::new( 0.3, 1, 1.0, 1.0);

        while !STOP.load(Ordering::Relaxed) {
            fluid.simulate();

            {
                let inputs = in_buf.input_buffer_mut();
                inputs.copy_from_slice(fluid.get_vertices());
            }
            in_buf.publish();
        }
    });
    
    sim_thread.join().expect("ERROR: could not join the sim thread");
    rendering_thread.join().expect("ERROR: could not join rendering thread");
    Ok(())
}
