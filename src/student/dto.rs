use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AddStudentDto {
    pub name: String,
    pub student_no: String,
    pub age: Option<i32>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub email: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct EditStudentDto {
    pub name: Option<String>,
    pub age: Option<i32>,
    pub grade: Option<String>,
    pub class_name: Option<String>,
    pub email: Option<String>,
}
