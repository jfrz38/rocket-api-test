use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct CreateUserRequestDto {
    pub username: String,
    pub password: String,
    pub email: String,
}
