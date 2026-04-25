use crate::users::user::domain::{dto::UserDto, vo::UserSearchVo};

pub trait UserFinderRepository: Send + Sync {
    fn get_users(&self) -> String;

    fn get_one_user(&self, id: i32) -> String;

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> UserDto;
}
