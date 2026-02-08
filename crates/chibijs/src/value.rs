use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum JsValue {
    Number(f64),
    String(String),
    Bool(bool),
    Undefined,
    Null,
}

impl fmt::Display for JsValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsValue::Number(n) => write!(f, "{n}"),
            JsValue::String(s) => write!(f, "{s}"),
            JsValue::Bool(b) => write!(f, "{b}"),
            JsValue::Undefined => write!(f, "undefined"),
            JsValue::Null => write!(f, "null"),
        }
    }
}
