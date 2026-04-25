use crate::users::user::domain::{
    error::UserValidationError,
    vo::{EmailVo, UsernameVo},
};

pub enum UserSearchVo {
    Email(EmailVo),
    Username(UsernameVo),
}

impl UserSearchVo {
    pub fn new(value: String) -> Result<Self, UserValidationError> {
        if value.contains('@') {
            return EmailVo::new(value).map(Self::Email);
        }

        UsernameVo::new(value).map(Self::Username)
    }
}
