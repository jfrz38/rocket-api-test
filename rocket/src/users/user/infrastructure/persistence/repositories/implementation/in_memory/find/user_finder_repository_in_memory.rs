use crate::users::user::{
    domain::{
        dto::UserDto,
        vo::UserSearchVo,
    },
    infrastructure::persistence::repositories::{
        implementation::in_memory::store::SharedUserStore, interface::find::UserFinderRepository,
    },
};

pub struct UserFinderRepositoryInMemoryImpl {
    pub store: SharedUserStore,
}

impl UserFinderRepository for UserFinderRepositoryInMemoryImpl {
    fn get_users(&self) -> Vec<UserDto> {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");

        users.clone()
    }

    fn get_one_user(&self, id: i32) -> Option<UserDto> {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");
        let index = (id - 1).max(0) as usize;

        users.get(index).cloned()
    }

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> Option<UserDto> {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");

        users
            .iter()
            .find(|user| matches_search(user, &search))
            .cloned()
    }
}

fn matches_search(user: &UserDto, search: &UserSearchVo) -> bool {
    match search {
        UserSearchVo::Email(email) => user.email == email.email,
        UserSearchVo::Username(username) => user.username == username.username,
    }
}
