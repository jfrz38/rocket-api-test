use rocket_api::users::user::domain::{error::UserValidationError, vo::EmailVo};

#[test]
fn creates_email_vo_when_email_is_valid() {
    let email = EmailVo::new(String::from("jose@example.com")).unwrap();

    assert_eq!(email.email, "jose@example.com");
}

#[test]
fn trims_email_before_creating_vo() {
    let email = EmailVo::new(String::from("  jose@example.com  ")).unwrap();

    assert_eq!(email.email, "jose@example.com");
}

#[test]
fn rejects_invalid_email() {
    let result = EmailVo::new(String::from("not-an-email"));

    assert!(matches!(result, Err(UserValidationError::InvalidEmail)));
}
