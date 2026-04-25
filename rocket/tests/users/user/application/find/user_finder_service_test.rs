use rocket_api::users::user::{
    application::{find::implementation::UserFinderServiceImpl, find::UserFinderService},
    domain::{dto::UserDto, vo::UserSearchVo},
    infrastructure::persistence::repositories::interface::find::UserFinderRepository,
};

struct UserFinderRepositoryStub;

impl UserFinderRepository for UserFinderRepositoryStub {
    fn get_users(&self) -> Vec<UserDto> {
        vec![UserDto {
            username: String::from("jose"),
            password: String::from("password"),
            email: String::from("jose@example.com"),
        }]
    }

    fn get_one_user(&self, id: i32) -> Option<UserDto> {
        Some(UserDto {
            username: format!("user-{}", id),
            password: String::from("password"),
            email: format!("user-{}@example.com", id),
        })
    }

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> Option<UserDto> {
        Some(match search {
            UserSearchVo::Email(email) => UserDto {
                username: String::from("user-from-email"),
                password: String::from("password"),
                email: email.email,
            },
            UserSearchVo::Username(username) => UserDto {
                username: username.username,
                password: String::from("password"),
                email: String::from("jose@example.com"),
            },
        })
    }
}

#[test]
fn delegates_user_list_lookup_to_repository() {
    let service = UserFinderServiceImpl {
        repository: UserFinderRepositoryStub,
    };

    assert_eq!(
        service.get_users(),
        vec![UserDto {
            username: String::from("jose"),
            password: String::from("password"),
            email: String::from("jose@example.com"),
        }]
    );
}

#[test]
fn delegates_single_user_lookup_to_repository() {
    let service = UserFinderServiceImpl {
        repository: UserFinderRepositoryStub,
    };

    assert_eq!(
        service.get_one_user(7),
        Some(UserDto {
            username: String::from("user-7"),
            password: String::from("password"),
            email: String::from("user-7@example.com"),
        })
    );
}

#[test]
fn delegates_username_or_email_lookup_to_repository() {
    let service = UserFinderServiceImpl {
        repository: UserFinderRepositoryStub,
    };

    let user =
        service.get_user_by_username_or_email(UserSearchVo::new(String::from("jose")).unwrap());

    let user = user.unwrap();

    assert_eq!(user.username, "jose");
    assert_eq!(user.email, "jose@example.com");
}
