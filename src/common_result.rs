use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct CommonResult<T: Serialize> {
    pub code: i32,
    pub msg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
}

impl<T: Serialize> CommonResult<T> {
    pub const CODE_SUCCESS: i32 = 200;
    pub const CODE_ERROR: i32 = 500;

    pub fn new(code: i32, msg: impl Into<String>, data: Option<T>) -> Self {
        Self {
            code,
            msg: msg.into(),
            data,
        }
    }

    pub fn set_code(mut self, code: i32) -> Self {
        self.code = code;
        self
    }

    pub fn set_msg(mut self, msg: impl Into<String>) -> Self {
        self.msg = msg.into();
        self
    }

    pub fn set_data(mut self, data: Option<T>) -> Self {
        self.data = data;
        self
    }

    pub fn ok() -> CommonResult<T> {
        CommonResult::new(Self::CODE_SUCCESS, "ok", None)
    }

    pub fn ok_msg(msg: impl Into<String>) -> CommonResult<T> {
        CommonResult::new(Self::CODE_SUCCESS, msg, None)
    }

    pub fn code(code: i32) -> CommonResult<T> {
        CommonResult::new(code, String::new(), None)
    }

    pub fn data(data: T) -> CommonResult<T> {
        CommonResult::new(Self::CODE_SUCCESS, "ok", Some(data))
    }

    pub fn error() -> CommonResult<T> {
        CommonResult::new(Self::CODE_ERROR, "An error has occurred.", None)
    }

    pub fn error_msg(msg: impl Into<String>) -> CommonResult<T> {
        CommonResult::new(Self::CODE_ERROR, msg, None)
    }

    pub fn get(code: i32, msg: impl Into<String>, data: Option<T>) -> CommonResult<T> {
        CommonResult::new(code, msg, data)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| String::from("{}"))
    }
}
