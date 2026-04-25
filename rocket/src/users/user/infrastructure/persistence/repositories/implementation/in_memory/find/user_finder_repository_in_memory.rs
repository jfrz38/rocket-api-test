use crate::users::user::{
    domain::{
        dto::UserDto,
        vo::{UserSearchVo, UsernameVo},
    },
    infrastructure::persistence::repositories::{
        implementation::in_memory::store::SharedUserStore, interface::find::UserFinderRepository,
    },
};

pub struct UserFinderRepositoryInMemoryImpl {
    pub store: SharedUserStore,
}

impl UserFinderRepository for UserFinderRepositoryInMemoryImpl {
    fn get_users(&self) -> String {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");

        if users.is_empty() {
            return String::from("No users found");
        }

        users
            .iter()
            .map(|user| user.username.clone())
            .collect::<Vec<String>>()
            .join(", ")
    }

    fn get_one_user(&self, id: i32) -> String {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");
        let index = (id - 1).max(0) as usize;

        users.get(index).map_or_else(
            || format!("user {} not found", id),
            |user| format!("{} <{}>", user.username, user.email),
        )
    }

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> UserDto {
        let users = self
            .store
            .lock()
            .expect("in-memory user store lock poisoned");

        users
            .iter()
            .find(|user| matches_search(user, &search))
            .cloned()
            .unwrap_or_else(|| fallback_user(search))
    }
}

fn matches_search(user: &UserDto, search: &UserSearchVo) -> bool {
    match search {
        UserSearchVo::Email(email) => user.email == email.email,
        UserSearchVo::Username(username) => user.username == username.username,
    }
}

fn fallback_user(search: UserSearchVo) -> UserDto {
    match search {
        UserSearchVo::Email(email) => UserDto {
            username: String::from("not-found"),
            password: String::from(""),
            email: email.email,
        },
        UserSearchVo::Username(UsernameVo { username }) => UserDto {
            username,
            password: String::from(""),
            email: String::from("not-found@example.com"),
        },
    }
}
