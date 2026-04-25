use std::sync::{Arc, Mutex};

use crate::users::user::domain::dto::UserDto;

pub type SharedUserStore = Arc<Mutex<Vec<UserDto>>>;

pub fn new_shared_user_store() -> SharedUserStore {
    Arc::new(Mutex::new(vec![
        UserDto {
            username: String::from("jose"),
            password: String::from("password"),
            email: String::from("jose@example.com"),
        },
        UserDto {
            username: String::from("rocket"),
            password: String::from("password"),
            email: String::from("rocket@example.com"),
        },
    ]))
}
