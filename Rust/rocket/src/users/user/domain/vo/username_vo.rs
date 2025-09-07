pub struct UsernameVo {
    pub username: String,
}

impl UsernameVo {
    pub fn new(username: String) -> Self {
        Self { username }
    }
}
