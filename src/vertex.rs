#[derive(Debug, Copy, Clone, Default)]
#[repr(C)]
pub struct Vertex {
    pub x: f32,
    pub y: f32,
}

impl From<(f32, f32)> for Vertex {
    fn from(val: (f32, f32)) -> Self {
        Self { x: val.0, y: val.1 }
    }
}
