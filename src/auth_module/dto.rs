use rocket::serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Deserialize)]
pub struct LoginDto {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RegisterDto {
    pub username: String,
    pub password: String,
    pub nickname: Option<String>,
    pub age: Option<i32>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct TokenVo {
    pub token: String,
    pub token_type: &'static str,
    pub expires_in: i64,
    pub user_id: i64,
    pub username: String,
}
