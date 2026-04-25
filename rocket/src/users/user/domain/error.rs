#[derive(Debug, PartialEq)]
pub enum UserValidationError {
    InvalidEmail,
    InvalidUsername,
}

impl UserValidationError {
    pub fn message(&self) -> &'static str {
        match self {
            UserValidationError::InvalidEmail => "email must contain a valid local part and domain",
            UserValidationError::InvalidUsername => {
                "username must contain at least 3 non-whitespace characters"
            }
        }
    }
}
