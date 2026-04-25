use crate::users::user::domain::error::UserValidationError;

pub struct UsernameVo {
    pub username: String,
}

impl UsernameVo {
    pub fn new(username: String) -> Result<Self, UserValidationError> {
        let username = username.trim().to_string();

        if username.len() < 3 {
            return Err(UserValidationError::InvalidUsername);
        }

        Ok(Self { username })
    }
}
