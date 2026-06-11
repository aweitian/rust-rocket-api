use sqlx::mysql::{MySqlPoolOptions, MySqlPool};
use std::sync::OnceLock;

pub static DB_POOL: OnceLock<MySqlPool> = OnceLock::new();

pub async fn init_pool() -> anyhow::Result<&'static MySqlPool> {
    let url_no_db = "mysql://root:root@127.0.0.1:3306";
    let pool_tmp = MySqlPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(url_no_db)
        .await?;

    sqlx::query("CREATE DATABASE IF NOT EXISTS `abc` DEFAULT CHARSET utf8mb4 COLLATE utf8mb4_unicode_ci")
        .execute(&pool_tmp)
        .await?;
    pool_tmp.close().await;

    let url = "mysql://root:root@127.0.0.1:3306/abc";
    let pool = MySqlPoolOptions::new()
        .max_connections(10)
        .min_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(15))
        .idle_timeout(std::time::Duration::from_secs(30))
        .connect(url)
        .await?;

    let _ = pool.acquire().await?;

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS `user` (
            `id` BIGINT NOT NULL AUTO_INCREMENT COMMENT '用户ID',
            `username` VARCHAR(64) NOT NULL COMMENT '用户名',
            `password` VARCHAR(128) NOT NULL COMMENT '密码',
            `nickname` VARCHAR(64) DEFAULT NULL COMMENT '昵称',
            `age` INT DEFAULT NULL COMMENT '年龄',
            `email` VARCHAR(128) DEFAULT NULL COMMENT '邮箱',
            `created_at` DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
            `updated_at` DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
            PRIMARY KEY (`id`),
            UNIQUE KEY `uk_username` (`username`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='用户表'"#,
    )
    .execute(&pool)
    .await?;

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS `student` (
            `id` BIGINT NOT NULL AUTO_INCREMENT COMMENT '学生ID',
            `name` VARCHAR(64) NOT NULL COMMENT '姓名',
            `student_no` VARCHAR(64) NOT NULL COMMENT '学号',
            `age` INT DEFAULT NULL COMMENT '年龄',
            `grade` VARCHAR(64) DEFAULT NULL COMMENT '年级',
            `class_name` VARCHAR(64) DEFAULT NULL COMMENT '班级',
            `email` VARCHAR(128) DEFAULT NULL COMMENT '邮箱',
            `created_at` DATETIME DEFAULT CURRENT_TIMESTAMP COMMENT '创建时间',
            `updated_at` DATETIME DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP COMMENT '更新时间',
            PRIMARY KEY (`id`),
            UNIQUE KEY `uk_student_no` (`student_no`)
        ) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COMMENT='学生表'"#,
    )
    .execute(&pool)
    .await?;

    let _ = DB_POOL.set(pool);
    Ok(DB_POOL.get().unwrap())
}

pub fn pool() -> &'static MySqlPool {
    DB_POOL.get().expect("DB pool not initialized")
}
