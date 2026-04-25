use rocket::serde::Serialize;

use crate::users::user::domain::dto::UserDto;

#[derive(Debug, Serialize, PartialEq)]
pub struct UserResponseDto {
    pub username: String,
    pub email: String,
}

impl From<UserDto> for UserResponseDto {
    fn from(user: UserDto) -> Self {
        Self {
            username: user.username,
            email: user.email,
        }
    }
}
