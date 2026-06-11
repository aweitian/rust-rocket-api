use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AddUserDto {
    pub username: String,
    pub password: String,
    pub nickname: Option<String>,
    pub age: Option<i32>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditUserDto {
    pub nickname: Option<String>,
    pub password: Option<String>,
    pub age: Option<i32>,
    pub email: Option<String>,
}
