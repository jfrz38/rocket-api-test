use rocket::serde::Serialize;
use serde::Deserialize;

#[derive(Serialize, Deserialize)]
pub struct UserDto {
    pub username: String,
    pub password: String,
    pub email: String,
}
