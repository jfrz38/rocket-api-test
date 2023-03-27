use crate::users::user::{infrastructure::persistence::repositories::interface::find::UserFinderRepository, domain::{dto::UserDto, vo::{EmailVo, UsernameVo}}};

pub struct UserFinderRepositoryMongoDbImpl { }

impl UserFinderRepository for UserFinderRepositoryMongoDbImpl {
    fn get_users(&self) -> String {
        String::from("Hola desde el repo de mongodb")
    }

    fn get_one_user(&self, id: i32) -> String {
        format!("user {} desde el repositorio de mongo db", id)
    }

    fn get_user_by_username_or_email(&self, username: UsernameVo, email: EmailVo) -> UserDto {
        UserDto{
            username: String::from(username.username + "VO"),
            password: String::from("password"),
            email: String::from(email.email + "VO")
        }
    }
}
