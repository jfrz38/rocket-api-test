use crate::users::user::domain::dto::UserDto;

pub trait UserCreatorController: Send + Sync {
    fn create_user(&self, user: UserDto) -> UserDto;
}
