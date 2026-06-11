use rocket::serde::json::Json;

use crate::common_result::CommonResult;
use crate::user::entity::User;
use crate::user::dto::{AddUserDto, EditUserDto};
use crate::user::service;

#[post("/users", format = "json", data = "<body>")]
async fn create(body: Json<AddUserDto>) -> Json<CommonResult<User>> {
    let dto = body.into_inner();
    let user = User {
        id: 0,
        username: dto.username,
        password: dto.password,
        nickname: dto.nickname,
        age: dto.age,
        email: dto.email,
        created_at: None,
        updated_at: None,
    };
    match service::create(user).await {
        Ok(u) => Json(CommonResult::data(u)),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[get("/users/<id>")]
async fn get_one(id: i64) -> Json<CommonResult<User>> {
    match service::find_by_id(id).await {
        Ok(Some(u)) => Json(CommonResult::data(u)),
        Ok(None) => Json(CommonResult::error_msg(format!("用户 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[get("/users")]
async fn list() -> Json<CommonResult<Vec<User>>> {
    match service::find_all().await {
        Ok(list) => Json(CommonResult::data(list)),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[put("/users/<id>", format = "json", data = "<body>")]
async fn update(id: i64, body: Json<EditUserDto>) -> Json<CommonResult<User>> {
    match service::update(id, body.into_inner()).await {
        Ok(Some(u)) => Json(CommonResult::data(u)),
        Ok(None) => Json(CommonResult::error_msg(format!("用户 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[delete("/users/<id>")]
async fn delete(id: i64) -> Json<CommonResult<()>> {
    match service::delete(id).await {
        Ok(true) => Json(CommonResult::ok_msg(format!("用户 {} 已删除", id))),
        Ok(false) => Json(CommonResult::error_msg(format!("用户 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![create, get_one, list, update, delete]
}
