use rocket::serde::json::Json;
use rocket::request::Request;

use crate::auth::guards::CurrentUser;
use crate::common_result::CommonResult;

#[get("/me")]
async fn me(user: CurrentUser) -> Json<CommonResult<serde_json::Value>> {
    let value = serde_json::json!({
        "user_id": user.user_id,
        "username": user.username,
    });
    Json(CommonResult::data(value))
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![me]
}

#[allow(dead_code)]
fn _unused(_req: &Request<'_>) {}
