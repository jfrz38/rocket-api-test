use crate::users::user::domain::{dto::UserDto, vo::UserSearchVo};

pub trait UserFinderRepository: Send + Sync {
    fn get_users(&self) -> Vec<UserDto>;

    fn get_one_user(&self, id: i32) -> Option<UserDto>;

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> Option<UserDto>;
}
