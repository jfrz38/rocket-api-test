use crate::users::user::domain::dto::UserDto;

pub trait UserCreatorService: Send + Sync {
    fn create_user(&self, user: UserDto) -> UserDto;
}
