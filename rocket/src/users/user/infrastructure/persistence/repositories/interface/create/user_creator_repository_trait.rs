use crate::users::user::domain::dto::UserDto;

pub trait UserCreatorRepository: Send + Sync {
    fn create_users(&self, user: UserDto) -> UserDto;
}
