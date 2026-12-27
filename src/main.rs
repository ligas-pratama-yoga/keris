mod ast;
mod lexer;
mod parser;

use std::fs;

use crate::{lexer::KerisLexer, parser::KerisParser};

fn main() {
    let content = fs::read_to_string("hello.keris").unwrap_or_else(|e| {
        eprintln!("Failed to read the file: {}", e);
        "".into()
    });

    let mut lexer = KerisLexer::new(&content);
    let tokens = lexer.tokenize();
    let mut parser = KerisParser::new(content, tokens);
    let doc = match parser.parse_document() {
        Ok(doc) => doc,
        Err(errors) => {
            for err in errors {
                eprintln!("Error detected in bytes {}: {}", err.pos, err.message);
            }
            std::process::exit(1);
        }
    };

    dbg!("{}", doc);
}
