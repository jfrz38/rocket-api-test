use crate::users::user::{
    application::find::UserFinderService,
    domain::{dto::UserDto, vo::UserSearchVo},
    infrastructure::controller::find::UserFinderController,
};
use rocket::{
    get,
    response::status::{BadRequest, NotFound},
    serde::json::Json,
};

use crate::users::user::domain::dto::UserResponseDto;

pub struct UserFinderControllerImpl<S: UserFinderService> {
    pub service: S,
}

impl<S: UserFinderService> UserFinderController for UserFinderControllerImpl<S> {
    fn get_users(&self) -> Vec<UserDto> {
        self.service.get_users()
    }

    fn get_one_users(&self, id: i32) -> Option<UserDto> {
        self.service.get_one_user(id)
    }

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> Option<UserDto> {
        self.service.get_user_by_username_or_email(search)
    }
}

#[get("/")]
pub fn get_all_users(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
) -> Json<Vec<UserResponseDto>> {
    Json(
        user_finder_controller
            .get_users()
            .into_iter()
            .map(UserResponseDto::from)
            .collect(),
    )
}

#[get("/<id>")]
pub fn get_one_user(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
    id: i32,
) -> Result<Json<UserResponseDto>, NotFound<String>> {
    user_finder_controller
        .get_one_users(id)
        .map(UserResponseDto::from)
        .map(Json)
        .ok_or_else(|| NotFound(format!("user {} not found", id)))
}

#[get("/user/<username>")]
pub fn get_user_by_username_or_email(
    user_finder_controller: &rocket::State<Box<dyn UserFinderController>>,
    username: String,
) -> Result<Json<UserResponseDto>, BadRequest<String>> {
    let search =
        UserSearchVo::new(username).map_err(|error| BadRequest(String::from(error.message())))?;

    user_finder_controller
        .get_user_by_username_or_email(search)
        .map(UserResponseDto::from)
        .map(Json)
        .ok_or_else(|| BadRequest(String::from("user not found")))
}
