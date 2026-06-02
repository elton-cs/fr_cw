use bevy::prelude::*;

#[derive(Component)]
pub struct LoginInput {
    pub placeholder: String,
    pub input: String,
}

impl LoginInput {
    pub const MAX_INPUT_LENGTH: usize = 25;

    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            placeholder: placeholder.into(),
            input: String::new(),
        }
    }
}
