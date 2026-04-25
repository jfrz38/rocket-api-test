use std::sync::{Arc, Mutex};

use rocket_api::users::user::{
    domain::{dto::UserDto, vo::UserSearchVo},
    infrastructure::persistence::repositories::{
        implementation::in_memory::{
            create::UserCreatorRepositoryInMemoryImpl, find::UserFinderRepositoryInMemoryImpl,
            store::SharedUserStore,
        },
        interface::{create::UserCreatorRepository, find::UserFinderRepository},
    },
};

fn empty_store() -> SharedUserStore {
    Arc::new(Mutex::new(Vec::new()))
}

fn user(username: &str, email: &str) -> UserDto {
    UserDto {
        username: String::from(username),
        password: String::from("password"),
        email: String::from(email),
    }
}

#[test]
fn created_users_are_available_to_finder_repository() {
    let store = empty_store();
    let creator = UserCreatorRepositoryInMemoryImpl {
        store: store.clone(),
    };
    let finder = UserFinderRepositoryInMemoryImpl { store };

    creator.create_users(user("jose", "jose@example.com"));

    let found =
        finder.get_user_by_username_or_email(UserSearchVo::new(String::from("jose")).unwrap());

    assert_eq!(found, Some(user("jose", "jose@example.com")));
}

#[test]
fn finds_user_by_email() {
    let store = empty_store();
    let creator = UserCreatorRepositoryInMemoryImpl {
        store: store.clone(),
    };
    let finder = UserFinderRepositoryInMemoryImpl { store };

    creator.create_users(user("rocket", "rocket@example.com"));

    let found = finder.get_user_by_username_or_email(
        UserSearchVo::new(String::from("rocket@example.com")).unwrap(),
    );

    assert_eq!(found, Some(user("rocket", "rocket@example.com")));
}

#[test]
fn lists_created_users() {
    let store = empty_store();
    let creator = UserCreatorRepositoryInMemoryImpl {
        store: store.clone(),
    };
    let finder = UserFinderRepositoryInMemoryImpl { store };

    creator.create_users(user("jose", "jose@example.com"));
    creator.create_users(user("rocket", "rocket@example.com"));

    assert_eq!(
        finder.get_users(),
        vec![
            user("jose", "jose@example.com"),
            user("rocket", "rocket@example.com")
        ]
    );
}
