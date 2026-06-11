use crate::auth::jwt;
use crate::db;
use crate::user::entity::User;
use crate::auth_module::dto::LoginDto;

pub async fn login(dto: LoginDto) -> Result<(i64, String, String), String> {
    let pool = db::pool();
    let row = sqlx::query_as::<_, User>("SELECT * FROM `user` WHERE username = ? LIMIT 1")
        .bind(&dto.username)
        .fetch_optional(pool)
        .await
        .map_err(|e| e.to_string())?;

    let user = match row {
        Some(u) => u,
        None => return Err("用户名或密码错误".to_string()),
    };

    let ok = jwt::verify_password(&dto.password, &user.password)?;
    if !ok {
        return Err("用户名或密码错误".to_string());
    }

    let token = jwt::encode_token(user.id, &user.username)?;
    Ok((user.id, user.username, token))
}
