use crate::users::user::{
    application::find::UserFinderService,
    domain::{
        dto::UserDto,
        vo::{EmailVo, UsernameVo},
    },
    infrastructure::controller::find::UserFinderController,
};
use rocket::{get, serde::json::Json};

pub struct UserFinderControllerImpl<S: UserFinderService> {
    pub service: S,
}

impl<S: UserFinderService> UserFinderController for UserFinderControllerImpl<S> {
    fn get_users(&self) -> String {
        self.service.get_users()
    }

    fn get_one_users(&self, id: i32) -> String {
        self.service.get_one_user(id)
    }

    fn get_user_by_username_or_email(&self, username: UsernameVo, email: EmailVo) -> UserDto {
        self.service.get_user_by_username_or_email(username, email)
    }
}

#[get("/")]
pub fn get_all_users(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
) -> String {
    user_finder_controller.get_users()
}

#[get("/<id>")]
pub fn get_one_user(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
    id: i32,
) -> String {
    user_finder_controller.get_one_users(id)
}

#[get("/user/<username>")]
pub fn get_user_by_username_or_email(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
    username: String,
) -> Json<UserDto> {
    Json(user_finder_controller.get_user_by_username_or_email(
        UsernameVo {
            username: username.clone(),
        },
        EmailVo {
            email: username.clone(),
        },
    ))
}
