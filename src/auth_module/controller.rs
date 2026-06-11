use rocket::serde::json::Json;

use crate::auth::jwt;
use crate::auth_module::dto::{LoginDto, RegisterDto, TokenVo};
use crate::auth_module::service;
use crate::common_result::CommonResult;
use crate::user::entity::User;
use crate::user::service as user_service;

#[post("/login", format = "json", data = "<body>")]
async fn login(body: Json<LoginDto>) -> Json<CommonResult<TokenVo>> {
    match service::login(body.into_inner()).await {
        Ok((user_id, username, token)) => Json(CommonResult::data(TokenVo {
            token,
            token_type: "Bearer",
            expires_in: crate::auth::JWT_EXPIRE_SECS,
            user_id,
            username,
        })),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[post("/register", format = "json", data = "<body>")]
async fn register(body: Json<RegisterDto>) -> Json<CommonResult<User>> {
    let dto = body.into_inner();
    let hash = match jwt::hash_password(&dto.password) {
        Ok(h) => h,
        Err(msg) => return Json(CommonResult::error_msg(msg)),
    };
    let user = User {
        id: 0,
        username: dto.username,
        password: hash,
        nickname: dto.nickname,
        age: dto.age,
        email: dto.email,
        created_at: None,
        updated_at: None,
    };
    match user_service::create(user).await {
        Ok(u) => Json(CommonResult::data(u)),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![login, register]
}
