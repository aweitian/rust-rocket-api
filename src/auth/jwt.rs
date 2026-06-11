use chrono::{Utc, Duration};
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::auth::JWT_SECRET;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i64,
    pub username: String,
    pub exp: i64,
    pub iat: i64,
}

#[derive(Debug)]
pub enum JwtError {
    Expired,
    Invalid,
    MissingSubject,
}

impl std::fmt::Display for JwtError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JwtError::Expired => write!(f, "Token 已过期"),
            JwtError::Invalid => write!(f, "Token 无效"),
            JwtError::MissingSubject => write!(f, "Token 缺少用户信息"),
        }
    }
}

impl std::error::Error for JwtError {}

pub fn encode_token(user_id: i64, username: &str) -> Result<String, String> {
    let now = Utc::now().timestamp();
    let exp = now + crate::auth::JWT_EXPIRE_SECS;
    let claims = Claims {
        sub: user_id,
        username: username.to_string(),
        exp,
        iat: now,
    };
    let header = Header::new(Algorithm::HS256);
    let key = EncodingKey::from_secret(JWT_SECRET);
    encode(&header, &claims, &key).map_err(|e| format!("JWT 生成失败: {e}"))
}

pub fn decode_token(token: &str) -> Result<Claims, JwtError> {
    let key = DecodingKey::from_secret(JWT_SECRET);
    let mut validation = Validation::new(Algorithm::HS256);
    let empty: Vec<String> = Vec::new();
    validation.set_audience(&empty);
    validation.set_issuer(&empty);
    validation.set_required_spec_claims(&[] as &[&str]);
    let data = decode::<Claims>(token, &key, &validation).map_err(|e| match e.kind() {
        jsonwebtoken::errors::ErrorKind::ExpiredSignature => JwtError::Expired,
        _ => JwtError::Invalid,
    })?;
    Ok(data.claims)
}

pub fn hash_password(password: &str) -> Result<String, String> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST).map_err(|e| format!("密码加密失败: {e}"))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, String> {
    bcrypt::verify(password, hash).map_err(|e| format!("密码校验失败: {e}"))
}

pub fn extract_bearer(auth_header: &str) -> Option<&str> {
    auth_header.strip_prefix("Bearer ").or_else(|| {
        auth_header.strip_prefix("bearer ")
    })
}

#[allow(dead_code)]
pub fn _unused_duration() -> Duration {
    Duration::seconds(0)
}
