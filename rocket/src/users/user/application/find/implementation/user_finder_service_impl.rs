use crate::users::user::{
    application::find::UserFinderService,
    domain::{dto::UserDto, vo::UserSearchVo},
    infrastructure::persistence::repositories::interface::find::UserFinderRepository,
};

pub struct UserFinderServiceImpl<R: UserFinderRepository> {
    pub repository: R,
}

impl<R: UserFinderRepository> UserFinderService for UserFinderServiceImpl<R> {
    fn get_users(&self) -> Vec<UserDto> {
        self.repository.get_users()
    }

    fn get_one_user(&self, id: i32) -> Option<UserDto> {
        self.repository.get_one_user(id)
    }

    fn get_user_by_username_or_email(&self, search: UserSearchVo) -> Option<UserDto> {
        self.repository.get_user_by_username_or_email(search)
    }
}
