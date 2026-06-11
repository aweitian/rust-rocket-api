#[macro_use]
extern crate rocket;

mod common_result;
mod db;
mod user;
mod student;
mod auth;
mod auth_module;
mod test_module;

use rocket::serde::json::Json;

use crate::auth::fairing::auth_fairing;
use crate::common_result::CommonResult;

#[get("/")]
fn index() -> Json<CommonResult<String>> {
    Json(CommonResult::ok_msg("Hello Rocket + MySQL CRUD 示例"))
}

#[launch]
fn rocket() -> _ {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("构建 tokio 运行时失败");

    rt.block_on(async {
        db::init_pool().await.expect("数据库初始化失败");
    });

    rocket::build()
        .attach(auth_fairing())
        .mount("/", rocket::routes![index])
        .mount("/", user::controller::routes())
        .mount("/", student::controller::routes())
        .mount("/auth", auth_module::controller::routes())
        .mount("/test", test_module::routes())
}
