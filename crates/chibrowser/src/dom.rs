use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum NodeType {
    Document,
    Element(String),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Node {
    pub node_type: NodeType,
    pub children: Vec<Node>,
}

impl Node {
    pub fn document() -> Self {
        Self {
            node_type: NodeType::Document,
            children: Vec::new(),
        }
    }

    pub fn element(tag: &str) -> Self {
        Self {
            node_type: NodeType::Element(tag.to_string()),
            children: Vec::new(),
        }
    }

    pub fn text(content: &str) -> Self {
        Self {
            node_type: NodeType::Text(content.to_string()),
            children: Vec::new(),
        }
    }

    pub fn add_child(&mut self, child: Node) {
        self.children.push(child);
    }

    fn fmt_indent(&self, f: &mut fmt::Formatter<'_>, indent: usize) -> fmt::Result {
        let pad = "  ".repeat(indent);
        match &self.node_type {
            NodeType::Document => {
                writeln!(f, "{pad}#document")?;
            }
            NodeType::Element(tag) => {
                writeln!(f, "{pad}<{tag}>")?;
            }
            NodeType::Text(text) => {
                writeln!(f, "{pad}\"{text}\"")?;
            }
        }
        for child in &self.children {
            child.fmt_indent(f, indent + 1)?;
        }
        Ok(())
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.fmt_indent(f, 0)
    }
}
