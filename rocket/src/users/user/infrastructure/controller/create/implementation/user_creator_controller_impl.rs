use rocket::{
    post,
    response::status::{BadRequest, Created},
    serde::json::Json,
};

use crate::users::user::{
    application::create::user_creator_service::UserCreatorService,
    domain::{
        dto::{CreateUserRequestDto, UserDto, UserResponseDto},
        vo::{EmailVo, UsernameVo},
    },
    infrastructure::controller::create::UserCreatorController,
};

pub struct UserCreatorControllerImpl<S: UserCreatorService> {
    pub service: S,
}

impl<S: UserCreatorService> UserCreatorController for UserCreatorControllerImpl<S> {
    fn create_user(&self, user: UserDto) -> UserDto {
        self.service.create_user(user)
    }
}

#[post("/", format = "application/json", data = "<user>")]
pub fn create_user(
    user_creator_controller: &rocket::State<Box<dyn UserCreatorController>>,
    user: Json<CreateUserRequestDto>,
) -> Result<Created<Json<UserResponseDto>>, BadRequest<String>> {
    let user = user.into_inner();
    let username = UsernameVo::new(user.username)
        .map_err(|error| BadRequest(String::from(error.message())))?;
    let email =
        EmailVo::new(user.email).map_err(|error| BadRequest(String::from(error.message())))?;

    let created_user = user_creator_controller.create_user(UserDto {
        username: username.username,
        password: user.password,
        email: email.email,
    });

    Ok(Created::new("/").body(Json(UserResponseDto::from(created_user))))
}
