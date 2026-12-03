use crate::modules::user::entity::User;

pub struct LoginResult {
    pub user: User,
    pub token: String,
    pub refresh_token: String,
    pub expires_in: u64,
}
