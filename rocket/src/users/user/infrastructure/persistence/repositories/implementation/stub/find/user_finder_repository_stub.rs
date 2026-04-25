use crate::users::user::{
    domain::{dto::UserDto, vo::UserSearchVo},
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

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> UserDto {
        match search {
            UserSearchVo::Email(email) => UserDto {
                username: String::from("stub-user"),
                password: String::from("password"),
                email: String::from(email.email + "VO"),
            },
            UserSearchVo::Username(username) => UserDto {
                username: String::from(username.username + "VO"),
                password: String::from("password"),
                email: String::from("stub@example.com"),
            },
        }
    }
}
