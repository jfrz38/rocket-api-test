use rocket_api::users::user::{
    application::{
        create::implementation::UserCreatorServiceImpl,
        create::user_creator_service::UserCreatorService,
    },
    domain::dto::UserDto,
    infrastructure::persistence::repositories::interface::create::UserCreatorRepository,
};

struct UserCreatorRepositoryStub;

impl UserCreatorRepository for UserCreatorRepositoryStub {
    fn create_users(&self, user: UserDto) -> UserDto {
        user
    }
}

#[test]
fn delegates_user_creation_to_repository() {
    let service = UserCreatorServiceImpl {
        repository: UserCreatorRepositoryStub,
    };

    let result = service.create_user(UserDto {
        username: String::from("jose"),
        password: String::from("secret"),
        email: String::from("jose@example.com"),
    });

    assert_eq!(
        result,
        UserDto {
            username: String::from("jose"),
            password: String::from("secret"),
            email: String::from("jose@example.com"),
        }
    );
}
