use chibicommon::{ChibiError, Result};

use crate::ast::{BinOp, Expr, Program, Stmt};
use crate::runtime::Environment;
use crate::value::JsValue;

pub fn interpret(program: &Program, env: &mut Environment) -> Result<JsValue> {
    let mut last = JsValue::Undefined;
    for stmt in program {
        last = exec_stmt(stmt, env)?;
    }
    Ok(last)
}

fn exec_stmt(stmt: &Stmt, env: &mut Environment) -> Result<JsValue> {
    match stmt {
        Stmt::Let { name, init } => {
            let value = eval_expr(init, env)?;
            env.set(name.clone(), value.clone());
            Ok(value)
        }
        Stmt::Expr(expr) => eval_expr(expr, env),
    }
}

fn eval_expr(expr: &Expr, env: &Environment) -> Result<JsValue> {
    match expr {
        Expr::Number(n) => Ok(JsValue::Number(*n)),
        Expr::String(s) => Ok(JsValue::String(s.clone())),
        Expr::Bool(b) => Ok(JsValue::Bool(*b)),
        Expr::Ident(name) => env
            .get(name)
            .cloned()
            .ok_or_else(|| ChibiError::Runtime(format!("{name} is not defined"))),
        Expr::BinaryOp { op, left, right } => {
            let l = eval_expr(left, env)?;
            let r = eval_expr(right, env)?;
            eval_binop(op, &l, &r)
        }
    }
}

fn eval_binop(op: &BinOp, left: &JsValue, right: &JsValue) -> Result<JsValue> {
    match (left, right) {
        (JsValue::Number(l), JsValue::Number(r)) => {
            let result = match op {
                BinOp::Add => l + r,
                BinOp::Sub => l - r,
                BinOp::Mul => l * r,
                BinOp::Div => l / r,
            };
            Ok(JsValue::Number(result))
        }
        (JsValue::String(l), JsValue::String(r)) if matches!(op, BinOp::Add) => {
            Ok(JsValue::String(format!("{l}{r}")))
        }
        _ => Err(ChibiError::Runtime(format!(
            "cannot apply {op:?} to {left:?} and {right:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;
    use crate::parser::parse;

    #[test]
    fn interpret_let_add() {
        let tokens = tokenize("let x = 1 + 2;").unwrap();
        let program = parse(tokens).unwrap();
        let mut env = Environment::new();
        let result = interpret(&program, &mut env).unwrap();
        assert_eq!(result, JsValue::Number(3.0));
        assert_eq!(env.get("x"), Some(&JsValue::Number(3.0)));
    }
}
