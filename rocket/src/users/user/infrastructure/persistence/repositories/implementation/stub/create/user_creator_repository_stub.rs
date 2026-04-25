use crate::users::user::infrastructure::persistence::repositories::interface::create::UserCreatorRepository;

pub struct UserCreatorRepositoryStubImpl {}

impl UserCreatorRepository for UserCreatorRepositoryStubImpl {
    fn create_users(&self, user: crate::users::user::domain::dto::UserDto) -> String {
        user.email
    }
}
