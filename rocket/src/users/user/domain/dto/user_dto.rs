use rocket::serde::Serialize;
use serde::Deserialize;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UserDto {
    pub username: String,
    pub password: String,
    pub email: String,
}
