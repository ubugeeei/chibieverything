use chibicommon::{ChibiError, Result};

use crate::dom::Node;

pub fn parse(input: &str) -> Result<Node> {
    let mut parser = HtmlParser::new(input);
    parser.parse_document()
}

struct HtmlParser {
    input: Vec<char>,
    pos: usize,
}

impl HtmlParser {
    fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
        }
    }

    fn eof(&self) -> bool {
        self.pos >= self.input.len()
    }

    fn current(&self) -> char {
        self.input[self.pos]
    }

    fn advance(&mut self) -> char {
        let ch = self.input[self.pos];
        self.pos += 1;
        ch
    }

    fn skip_whitespace(&mut self) {
        while !self.eof() && self.current().is_whitespace() {
            self.advance();
        }
    }

    fn parse_document(&mut self) -> Result<Node> {
        let mut doc = Node::document();
        self.skip_whitespace();
        while !self.eof() {
            let node = self.parse_node()?;
            doc.add_child(node);
            self.skip_whitespace();
        }
        Ok(doc)
    }

    fn parse_node(&mut self) -> Result<Node> {
        if self.current() == '<' {
            self.parse_element()
        } else {
            self.parse_text()
        }
    }

    fn parse_text(&mut self) -> Result<Node> {
        let mut text = String::new();
        while !self.eof() && self.current() != '<' {
            text.push(self.advance());
        }
        Ok(Node::text(text.trim()))
    }

    fn parse_element(&mut self) -> Result<Node> {
        // Opening tag
        self.expect('<')?;
        let tag = self.parse_tag_name()?;
        self.expect('>')?;

        let mut element = Node::element(&tag);

        // Children
        loop {
            self.skip_whitespace();
            if self.eof() {
                break;
            }
            // Check for closing tag
            if self.pos + 1 < self.input.len()
                && self.current() == '<'
                && self.input[self.pos + 1] == '/'
            {
                break;
            }
            let child = self.parse_node()?;
            element.add_child(child);
        }

        // Closing tag
        self.expect('<')?;
        self.expect('/')?;
        let closing_tag = self.parse_tag_name()?;
        self.expect('>')?;

        if tag != closing_tag {
            return Err(ChibiError::Parse(format!(
                "mismatched tags: <{tag}> and </{closing_tag}>"
            )));
        }

        Ok(element)
    }

    fn parse_tag_name(&mut self) -> Result<String> {
        let mut name = String::new();
        while !self.eof() && self.current().is_alphanumeric() {
            name.push(self.advance());
        }
        if name.is_empty() {
            return Err(ChibiError::Parse("expected tag name".into()));
        }
        Ok(name)
    }

    fn expect(&mut self, ch: char) -> Result<()> {
        if self.eof() || self.current() != ch {
            let got = if self.eof() {
                "EOF".to_string()
            } else {
                self.current().to_string()
            };
            return Err(ChibiError::Parse(format!("expected '{ch}', got '{got}'")));
        }
        self.advance();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dom::NodeType;

    #[test]
    fn parse_simple_html() {
        let doc = parse("<html><body><p>Hello</p></body></html>").unwrap();
        assert_eq!(doc.node_type, NodeType::Document);
        assert_eq!(doc.children.len(), 1);

        let html = &doc.children[0];
        assert_eq!(html.node_type, NodeType::Element("html".into()));

        let body = &html.children[0];
        assert_eq!(body.node_type, NodeType::Element("body".into()));

        let p = &body.children[0];
        assert_eq!(p.node_type, NodeType::Element("p".into()));

        let text = &p.children[0];
        assert_eq!(text.node_type, NodeType::Text("Hello".into()));
    }
}
