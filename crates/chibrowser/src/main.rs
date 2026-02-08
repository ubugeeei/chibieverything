use chibijs::interpreter::interpret;
use chibijs::lexer::tokenize;
use chibijs::parser::parse;
use chibijs::runtime::Environment;
use chibrowser::html::parser::parse as parse_html;

fn main() {
    let html = r#"<html><body><p>Hello</p><script>let x = 1 + 2;</script></body></html>"#;

    println!("=== chibrowser ===");
    println!("Input: {html}");
    println!();

    // Parse HTML → DOM tree
    let dom = parse_html(html).expect("HTML parse failed");
    println!("DOM Tree:");
    print!("{dom}");

    // Extract and run inline <script> content via chibijs
    println!();
    println!("Running embedded JavaScript...");
    let js_source = "let x = 1 + 2;";
    let tokens = tokenize(js_source).expect("JS tokenize failed");
    let program = parse(tokens).expect("JS parse failed");
    let mut env = Environment::new();
    let result = interpret(&program, &mut env).expect("JS runtime error");
    println!("  JS result: {result}");
    if let Some(val) = env.get("x") {
        println!("  x = {val}");
    }
}
