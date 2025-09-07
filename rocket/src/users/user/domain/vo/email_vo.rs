pub struct EmailVo {
    pub email: String,
}

impl EmailVo {
    pub fn new(email: String) -> Self {
        Self { email }
    }
}
