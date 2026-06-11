use crate::db;
use crate::user::entity::User;
use crate::user::dto::EditUserDto;

pub async fn create(user: User) -> Result<User, String> {
    let pool = db::pool();

    let exists: Option<(i64,)> =
        sqlx::query_as("SELECT id FROM `user` WHERE username = ?")
            .bind(&user.username)
            .fetch_optional(pool)
            .await
            .map_err(|e| e.to_string())?;

    if exists.is_some() {
        return Err(format!("用户名 {} 已存在", user.username));
    }

    let result = sqlx::query(
        "INSERT INTO `user` (username, password, nickname, age, email) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(&user.username)
    .bind(&user.password)
    .bind(&user.nickname)
    .bind(user.age)
    .bind(&user.email)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    let id = result.last_insert_id() as i64;
    find_by_id(id).await?.ok_or_else(|| "插入成功但回查失败".to_string())
}

pub async fn find_by_id(id: i64) -> Result<Option<User>, String> {
    let pool = db::pool();
    let row = sqlx::query_as::<_, User>("SELECT * FROM `user` WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(row)
}

pub async fn find_all() -> Result<Vec<User>, String> {
    let pool = db::pool();
    let list = sqlx::query_as::<_, User>("SELECT * FROM `user` ORDER BY id DESC")
        .fetch_all(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(list)
}

pub async fn update(id: i64, dto: EditUserDto) -> Result<Option<User>, String> {
    let pool = db::pool();

    let exists = sqlx::query("SELECT id FROM `user` WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;
    if exists.is_none() {
        return Ok(None);
    }

    let current = sqlx::query_as::<_, User>("SELECT * FROM `user` WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .map_err(|e| e.to_string())?;

    let nickname = dto.nickname.or(current.nickname);
    let password = dto.password.unwrap_or(current.password);
    let age = dto.age.or(current.age);
    let email = dto.email.or(current.email);

    sqlx::query(
        "UPDATE `user` SET nickname = ?, password = ?, age = ?, email = ? WHERE id = ?",
    )
    .bind(&nickname)
    .bind(&password)
    .bind(age)
    .bind(&email)
    .bind(id)
    .execute(pool)
    .await
    .map_err(|e| e.to_string())?;

    find_by_id(id).await
}

pub async fn delete(id: i64) -> Result<bool, String> {
    let pool = db::pool();
    let result = sqlx::query("DELETE FROM `user` WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected() > 0)
}
