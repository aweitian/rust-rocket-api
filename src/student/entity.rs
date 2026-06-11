use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Student {
    #[sqlx(default)]
    pub id: i64,
    pub name: String,
    pub student_no: String,
    pub age: Option<i32>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub email: Option<String>,
    #[sqlx(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[sqlx(default)]
    pub updated_at: Option<DateTime<Utc>>,
}
