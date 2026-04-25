use rocket_api::users::user::domain::{error::UserValidationError, vo::UsernameVo};

#[test]
fn creates_username_vo_when_username_is_valid() {
    let username = UsernameVo::new(String::from("jose")).unwrap();

    assert_eq!(username.username, "jose");
}

#[test]
fn trims_username_before_creating_vo() {
    let username = UsernameVo::new(String::from("  jose  ")).unwrap();

    assert_eq!(username.username, "jose");
}

#[test]
fn rejects_short_username() {
    let result = UsernameVo::new(String::from("jo"));

    assert!(matches!(result, Err(UserValidationError::InvalidUsername)));
}
