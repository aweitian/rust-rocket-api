use rocket::serde::json::Json;

use crate::common_result::CommonResult;
use crate::student::entity::Student;
use crate::student::dto::{AddStudentDto, EditStudentDto};
use crate::student::service;

#[post("/students", format = "json", data = "<body>")]
async fn create(body: Json<AddStudentDto>) -> Json<CommonResult<Student>> {
    let dto = body.into_inner();
    let student = Student {
        id: 0,
        name: dto.name,
        student_no: dto.student_no,
        age: dto.age,
        grade: dto.grade,
        class_name: dto.class_name,
        email: dto.email,
        created_at: None,
        updated_at: None,
    };
    match service::create(student).await {
        Ok(s) => Json(CommonResult::data(s)),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[get("/students/<id>")]
async fn get_one(id: i64) -> Json<CommonResult<Student>> {
    match service::find_by_id(id).await {
        Ok(Some(s)) => Json(CommonResult::data(s)),
        Ok(None) => Json(CommonResult::error_msg(format!("学生 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[get("/students")]
async fn list() -> Json<CommonResult<Vec<Student>>> {
    match service::find_all().await {
        Ok(list) => Json(CommonResult::data(list)),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[put("/students/<id>", format = "json", data = "<body>")]
async fn update(id: i64, body: Json<EditStudentDto>) -> Json<CommonResult<Student>> {
    match service::update(id, body.into_inner()).await {
        Ok(Some(s)) => Json(CommonResult::data(s)),
        Ok(None) => Json(CommonResult::error_msg(format!("学生 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

#[delete("/students/<id>")]
async fn delete(id: i64) -> Json<CommonResult<()>> {
    match service::delete(id).await {
        Ok(true) => Json(CommonResult::ok_msg(format!("学生 {} 已删除", id))),
        Ok(false) => Json(CommonResult::error_msg(format!("学生 {} 不存在", id))),
        Err(msg) => Json(CommonResult::error_msg(msg)),
    }
}

pub fn routes() -> Vec<rocket::Route> {
    rocket::routes![create, get_one, list, update, delete]
}
