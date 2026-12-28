#[derive(Debug)]
pub enum AppErr {
    GlfwInitErr(glfw::InitError),
}

impl From<glfw::InitError> for AppErr {
    fn from(value: glfw::InitError) -> Self {
        Self::GlfwInitErr(value)
    }
}
