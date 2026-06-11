use crate::db;
use crate::student::entity::Student;
use crate::student::dto::EditStudentDto;

pub async fn create(student: Student) -> Result<Student, String> {
    let pool = db::pool();

    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM `student` WHERE student_no = ?")
            .bind(&student.student_no)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;

    if exists.is_some() {
        return Err(format!("学号 {} 已存在", student.student_no));
    }

    let result = sqlx::query(
        "INSERT INTO `student` (name, student_no, age, grade, class_name, email) VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&student.name)
    .bind(&student.student_no)
    .bind(student.age)
    .bind(&student.grade)
    .bind(&student.class_name)
    .bind(&student.email)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    let id = result.last_insert_id() as i64;
    find_by_id(id).await?.ok_or_else(|| "插入成功但回查失败".to_string())
}

pub async fn find_by_id(id: i64) -> Result<Option<Student>, String> {
    let pool = db::pool();
    let row = sqlx::query_as::<_, Student>("SELECT * FROM `student` WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(row)
}

pub async fn find_all() -> Result<Vec<Student>, String> {
    let pool = db::pool();
    let list = sqlx::query_as::<_, Student>("SELECT * FROM `student` ORDER BY id DESC")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(list)
}

pub async fn update(id: i64, dto: EditStudentDto) -> Result<Option<Student>, String> {
    let pool = db::pool();

    let exists = sqlx::query("SELECT id FROM `student` WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    if exists.is_none() {
        return Ok(None);
    }

    let current = sqlx::query_as::<_, Student>("SELECT * FROM `student` WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|e| e.to_string())?;

    let name = dto.name.unwrap_or(current.name);
    let age = dto.age.or(current.age);
    let grade = dto.grade.or(current.grade);
    let class_name = dto.class_name.or(current.class_name);
    let email = dto.email.or(current.email);

    sqlx::query(
        "UPDATE `student` SET name = ?, age = ?, grade = ?, class_name = ?, email = ? WHERE id = ?",
    )
    .bind(&name)
    .bind(age)
    .bind(&grade)
    .bind(&class_name)
    .bind(&email)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    find_by_id(id).await
}

pub async fn delete(id: i64) -> Result<bool, String> {
    let pool = db::pool();
    let result = sqlx::query("DELETE FROM `student` WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected() > 0)
}
