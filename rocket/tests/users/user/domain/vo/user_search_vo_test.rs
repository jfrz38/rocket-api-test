use rocket_api::users::user::domain::{
    error::UserValidationError,
    vo::{UserSearchVo, UsernameVo},
};

#[test]
fn creates_username_search_when_value_is_not_an_email() {
    let search = UserSearchVo::new(String::from("jose")).unwrap();

    match search {
        UserSearchVo::Username(UsernameVo { username }) => assert_eq!(username, "jose"),
        UserSearchVo::Email(_) => panic!("expected username search"),
    }
}

#[test]
fn creates_email_search_when_value_contains_at_symbol() {
    let search = UserSearchVo::new(String::from("jose@example.com")).unwrap();

    match search {
        UserSearchVo::Email(email) => assert_eq!(email.email, "jose@example.com"),
        UserSearchVo::Username(_) => panic!("expected email search"),
    }
}

#[test]
fn rejects_invalid_search_value() {
    let result = UserSearchVo::new(String::from("jo"));

    assert!(matches!(result, Err(UserValidationError::InvalidUsername)));
}
