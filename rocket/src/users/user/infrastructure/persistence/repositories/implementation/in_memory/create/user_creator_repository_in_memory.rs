use crate::users::user::{
    domain::dto::UserDto,
    infrastructure::persistence::repositories::{
        implementation::in_memory::store::SharedUserStore, interface::create::UserCreatorRepository,
    },
};

pub struct UserCreatorRepositoryInMemoryImpl {
    pub store: SharedUserStore,
}

impl UserCreatorRepository for UserCreatorRepositoryInMemoryImpl {
    fn create_users(&self, user: UserDto) -> String {
        let email = user.email.clone();
        let mut users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");

        users.push(user);

        email
    }
}
