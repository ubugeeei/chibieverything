use chibicommon::{ChibiError, Result};

use crate::lexer::Token;
use crate::types::Type;

#[derive(Debug, PartialEq)]
pub enum Expr {
    Number(i64),
}

#[derive(Debug, PartialEq)]
pub enum Stmt {
    Return(Expr),
}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub return_type: Type,
    pub body: Vec<Stmt>,
}

#[derive(Debug, PartialEq)]
pub struct Program {
    pub functions: Vec<Function>,
}

struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    fn advance(&mut self) -> &Token {
        let tok = &self.tokens[self.pos];
        self.pos += 1;
        tok
    }

    fn expect(&mut self, expected: &Token) -> Result<()> {
        let tok = self.advance().clone();
        if &tok != expected {
            return Err(ChibiError::Parse(format!(
                "expected {expected:?}, got {tok:?}"
            )));
        }
        Ok(())
    }

    fn parse_program(&mut self) -> Result<Program> {
        let mut functions = Vec::new();
        while *self.peek() != Token::Eof {
            functions.push(self.parse_function()?);
        }
        Ok(Program { functions })
    }

    fn parse_function(&mut self) -> Result<Function> {
        // type
        self.expect(&Token::Int)?;
        let return_type = Type::Int;

        // name
        let name = match self.advance().clone() {
            Token::Ident(name) => name,
            tok => {
                return Err(ChibiError::Parse(format!(
                    "expected identifier, got {tok:?}"
                )))
            }
        };

        self.expect(&Token::LParen)?;
        self.expect(&Token::RParen)?;
        self.expect(&Token::LBrace)?;

        let mut body = Vec::new();
        while *self.peek() != Token::RBrace {
            body.push(self.parse_stmt()?);
        }
        self.expect(&Token::RBrace)?;

        Ok(Function {
            name,
            return_type,
            body,
        })
    }

    fn parse_stmt(&mut self) -> Result<Stmt> {
        self.expect(&Token::Return)?;
        let expr = self.parse_expr()?;
        self.expect(&Token::Semicolon)?;
        Ok(Stmt::Return(expr))
    }

    fn parse_expr(&mut self) -> Result<Expr> {
        match self.advance().clone() {
            Token::Number(n) => Ok(Expr::Number(n)),
            tok => Err(ChibiError::Parse(format!(
                "expected expression, got {tok:?}"
            ))),
        }
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program> {
    let mut parser = Parser::new(tokens);
    parser.parse_program()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    #[test]
    fn parse_return_42() {
        let tokens = tokenize("int main() { return 42; }").unwrap();
        let program = parse(tokens).unwrap();
        assert_eq!(
            program,
            Program {
                functions: vec![Function {
                    name: "main".into(),
                    return_type: Type::Int,
                    body: vec![Stmt::Return(Expr::Number(42))],
                }],
            }
        );
    }
}
