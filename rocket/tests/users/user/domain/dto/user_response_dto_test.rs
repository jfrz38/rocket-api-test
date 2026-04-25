use rocket_api::users::user::domain::dto::{UserDto, UserResponseDto};

#[test]
fn maps_user_dto_to_response_without_password() {
    let response = UserResponseDto::from(UserDto {
        username: String::from("jose"),
        password: String::from("secret"),
        email: String::from("jose@example.com"),
    });

    assert_eq!(
        response,
        UserResponseDto {
            username: String::from("jose"),
            email: String::from("jose@example.com"),
        }
    );
}
