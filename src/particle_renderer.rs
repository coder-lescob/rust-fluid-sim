use gl::types::*;
use anyhow::Result;
use crate::shader::{Shader, ShaderError};
use crate::vec2::Vec2;

pub const DISPLAY_SCALE: f32 = 0.01;
pub const PARTICLE_SIZE: f32 = 0.06;

pub struct ParticleRenderer<const PARTICLE_COUNT: usize> {
    program: GLuint,
    vao: GLuint,
    vbo: GLuint,
}

impl<const PARTICLE_COUNT: usize> ParticleRenderer<PARTICLE_COUNT> {
    pub fn new() -> Result<Self> {
       let program = {
            println!("[INFO] creating program...");
            let prog = unsafe { gl::CreateProgram() };
            let vertex = Shader::<{ gl::VERTEX_SHADER   }>::from_file("shaders/particles/vertex.glsl")?;
            let frag   = Shader::<{ gl::FRAGMENT_SHADER }>::from_file("shaders/particles/frag.glsl")?;
            let geo    = Shader::<{ gl::GEOMETRY_SHADER }>::from_file("shaders/particles/geo.glsl")?;
            
            // attache all shaders
            unsafe { gl::AttachShader(prog, vertex.0) };
            unsafe { gl::AttachShader(prog, frag.0  ) };
            unsafe { gl::AttachShader(prog, geo.0   ) };

            unsafe { gl::LinkProgram(prog) };

            // check for linking errors
            let mut success = 0;
            unsafe { gl::GetProgramiv(prog, gl::LINK_STATUS, &mut success as *mut i32) };

            if success == 0 {
                unsafe { gl::DeleteProgram(prog) };
                let mut error_buf = String::with_capacity(512);
                unsafe { gl::GetProgramInfoLog(prog, 512, std::ptr::null::<i32>() as *mut i32, error_buf.as_mut_ptr() as *mut i8) };
                unsafe { 
                    let len = libc::strlen(error_buf.as_ptr() as *mut i8);
                    error_buf.as_mut_vec().set_len(len); 
                };

                // bad things happened...
                return Err(ShaderError::CompileErr(error_buf).into());
            }
            println!("[INFO] Program compilation and linking successful");
            prog
        };
        
        // generate VAO and VBO
        let (mut vao, mut vbo) = (0, 0);
        unsafe { gl::GenVertexArrays(1,  &mut vao as *mut GLuint) };
        unsafe { gl::GenBuffers     (1, &mut vbo as *mut GLuint) };

        unsafe { gl::BindVertexArray(vao) };
        unsafe {
            gl::BindBuffer(gl::ARRAY_BUFFER, vbo);
            gl::BufferData(gl::ARRAY_BUFFER, (size_of::<[Vec2; PARTICLE_COUNT]>()) as isize, std::ptr::null(), gl::DYNAMIC_DRAW);
            
            // allocate the VBO to the right shader
            gl::VertexAttribPointer(0, 2, gl::FLOAT, gl::FALSE, size_of::<Vec2>() as i32, std::ptr::null());
            gl::EnableVertexAttribArray(0);
        }
        unsafe { gl::BindVertexArray(0) };

        Ok(Self { program, vao, vbo })
    }
    
    /// WARNING: The length if particles must be PARTICLE_COUNT
    pub fn render(&self, particles: &[Vec2], screen_size: (f32, f32)) {
        unsafe { gl::UseProgram     (self.program)                               };
        unsafe { gl::BindVertexArray(self.vao)                            };
        unsafe { gl::BindBuffer     (gl::ARRAY_BUFFER, self.vbo) };
        unsafe {
            // write the particles to the buffer
            gl::BufferSubData(gl::ARRAY_BUFFER, 0, size_of::<[Vec2; PARTICLE_COUNT]>() as isize, particles.as_ptr() as *const std::ffi::c_void);
            
            // send the uniforms to the gpu
            gl::Uniform2f(gl::GetUniformLocation(self.program, c"window_size"  .as_ptr()), screen_size.0 * DISPLAY_SCALE, screen_size.1 * DISPLAY_SCALE);
            gl::Uniform1f(gl::GetUniformLocation(self.program, c"particle_size".as_ptr()), PARTICLE_SIZE);
            gl::DrawArrays(gl::POINTS, 0, PARTICLE_COUNT as i32);
        }
        unsafe { gl::BindVertexArray(0) };
    }
}

impl<const PARTICLE_COUNT: usize> Drop for ParticleRenderer<PARTICLE_COUNT> {
    fn drop(&mut self) {
        unsafe {
            if self.program > 0 { gl::DeleteProgram     (self.program);                                 }
            if self.vao > 0     { gl::DeleteVertexArrays(1,  &self.vao as *const GLuint);    }
            if self.vbo > 0     { gl::DeleteBuffers     (1, &self.vbo as *const GLuint );   }
        }
    }
}
