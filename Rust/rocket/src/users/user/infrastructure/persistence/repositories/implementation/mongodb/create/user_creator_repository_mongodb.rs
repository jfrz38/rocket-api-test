use crate::users::user::infrastructure::persistence::repositories::interface::create::UserCreatorRepository;

pub struct UserCreatorRepositoryMongoDbImpl { }

impl UserCreatorRepository for UserCreatorRepositoryMongoDbImpl {
    fn create_users(&self, user: crate::users::user::domain::dto::UserDto) -> String {
        user.email
    }
}
