use crate::users::user::{domain::dto::UserDto, infrastructure::persistence::repositories::interface::create::UserCreatorRepository, application::create::user_creator_service::UserCreatorService};

pub struct UserCreatorServiceImpl<R: UserCreatorRepository> {
    pub repository: R,
}

impl <R: UserCreatorRepository>UserCreatorService for UserCreatorServiceImpl<R> {
    fn create_user(&self, user: UserDto)-> String {
        self.repository.create_users(user)
    }
}
