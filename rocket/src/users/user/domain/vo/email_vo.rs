use crate::users::user::domain::error::UserValidationError;

pub struct EmailVo {
    pub email: String,
}

impl EmailVo {
    pub fn new(email: String) -> Result<Self, UserValidationError> {
        let email = email.trim().to_string();

        if !Self::is_valid(&email) {
            return Err(UserValidationError::InvalidEmail);
        }

        Ok(Self { email })
    }

    fn is_valid(email: &str) -> bool {
        let Some((local_part, domain)) = email.split_once('@') else {
            return false;
        };

        !local_part.is_empty()
            && domain.contains('.')
            && !domain.starts_with('.')
            && !domain.ends_with('.')
    }
}
