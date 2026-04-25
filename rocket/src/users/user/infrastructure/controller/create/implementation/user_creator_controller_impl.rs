use rocket::{post, serde::json::Json};

use crate::users::user::{
    application::create::user_creator_service::UserCreatorService, domain::dto::UserDto,
    infrastructure::controller::create::UserCreatorController,
};

pub struct UserCreatorControllerImpl<S: UserCreatorService> {
    pub service: S,
}

impl<S: UserCreatorService> UserCreatorController for UserCreatorControllerImpl<S> {
    fn create_user(&self, user: UserDto) -> String {
        self.service.create_user(user)
    }
}

#[post("/", format = "application/json", data = "<user>")]
pub fn create_user(
    user_creator_controller: &rocket::State<Box<dyn UserCreatorController>>,
    user: Json<UserDto>,
) -> String {
    user_creator_controller.create_user(user.into_inner())
}
