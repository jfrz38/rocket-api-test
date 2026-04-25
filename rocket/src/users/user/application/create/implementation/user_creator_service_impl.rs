use crate::users::user::{
    application::create::user_creator_service::UserCreatorService, domain::dto::UserDto,
    infrastructure::persistence::repositories::interface::create::UserCreatorRepository,
};

pub struct UserCreatorServiceImpl<R: UserCreatorRepository> {
    pub repository: R,
}

impl<R: UserCreatorRepository> UserCreatorService for UserCreatorServiceImpl<R> {
    fn create_user(&self, user: UserDto) -> UserDto {
        self.repository.create_users(user)
    }
}
