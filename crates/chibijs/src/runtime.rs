use std::collections::HashMap;

use crate::value::JsValue;

pub struct Environment {
    variables: HashMap<String, JsValue>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn get(&self, name: &str) -> Option<&JsValue> {
        self.variables.get(name)
    }

    pub fn set(&mut self, name: String, value: JsValue) {
        self.variables.insert(name, value);
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::new()
    }
}
