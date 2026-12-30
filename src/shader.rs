use std::fs;
use std::error::Error;
use gl::types::*;
use anyhow::Result;

pub struct Shader<const TYPE: GLenum>(pub GLuint);

#[derive(Debug)]
pub enum ShaderError {
    CompileErr(String),
}

impl std::fmt::Display for ShaderError {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            ShaderError::CompileErr(str) => { write!(fmt, "Compilation error: {}", str) }
        }
    }
}

impl Error for ShaderError {}

impl<const TYPE: GLenum> Shader<TYPE> {
    pub fn from_file(path: &'static str) -> Result<Self> {
        let shader: GLuint = {
            // read shader
            let source_text = fs::read_to_string(path)?;
            let source_code = std::ffi::CString::new(source_text.as_str())?;
            
            // load and compiler shader
            let bind: GLuint = unsafe {
                let bind = gl::CreateShader(TYPE);
                gl::ShaderSource(bind, 1, &source_code.as_ptr(), std::ptr::null());
                gl::CompileShader(bind);
                bind
            };

            // check for compilation errors
            let mut success = 0;
            unsafe { gl::GetShaderiv(bind, gl::COMPILE_STATUS, &mut success as *mut i32) };

            if success == 0 {
                unsafe { gl::DeleteShader(bind) };
                let error_buf = std::ffi::CString::default();
                unsafe { gl::GetShaderInfoLog(bind, 512, std::ptr::null::<i32>() as *mut i32, error_buf.as_ptr() as *mut i8) };
                
                // bad things happened...
                println!("[ERROR] compilation of {path} failed");
                let len = unsafe { libc::strlen(error_buf.as_ptr()) };
                return Err(ShaderError::CompileErr(unsafe { String::from_raw_parts(error_buf.as_ptr() as *mut u8, len, len) }).into());
            }

            bind
        };
        Ok(Self(shader))
    }
}

impl<const TYPE: GLenum> Drop for Shader<TYPE> {
    fn drop(&mut self) {
        if self.0 > 0 {
            unsafe { gl::DeleteShader(self.0) };
        }
    }
}
