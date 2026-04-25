use crate::users::user::{
    domain::{
        dto::UserDto,
        vo::{EmailVo, UsernameVo},
    },
    infrastructure::persistence::repositories::interface::find::UserFinderRepository,
};

pub struct UserFinderRepositoryStubImpl {}

impl UserFinderRepository for UserFinderRepositoryStubImpl {
    fn get_users(&self) -> String {
        String::from("Hello from the stub repository")
    }

    fn get_one_user(&self, id: i32) -> String {
        format!("user {} from the stub repository", id)
    }

    fn get_user_by_username_or_email(&self, username: UsernameVo, email: EmailVo) -> UserDto {
        UserDto {
            username: String::from(username.username + "VO"),
            password: String::from("password"),
            email: String::from(email.email + "VO"),
        }
    }
}
