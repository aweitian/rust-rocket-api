pub mod jwt;
pub mod fairing;
pub mod guards;

pub use jwt::{Claims, JwtError};
pub use fairing::auth_fairing;
pub use guards::CurrentUser;

pub const JWT_SECRET: &[u8] = b"hello-rocket-jwt-secret-key-change-in-production";
pub const JWT_EXPIRE_SECS: i64 = 60 * 60 * 24 * 7;

pub const ANONYMOUS_PATHS: &[&str] = &[
    "/",
    "/auth/login",
    "/auth/register",
    "/<catch_all>",
];
