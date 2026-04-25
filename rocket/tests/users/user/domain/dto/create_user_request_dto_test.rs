use rocket_api::users::user::domain::dto::CreateUserRequestDto;

#[test]
fn deserializes_create_user_request_from_json() {
    let request: CreateUserRequestDto = serde_json::from_str(
        r#"{
            "username": "jose",
            "password": "secret",
            "email": "jose@example.com"
        }"#,
    )
    .unwrap();

    assert_eq!(request.username, "jose");
    assert_eq!(request.password, "secret");
    assert_eq!(request.email, "jose@example.com");
}
