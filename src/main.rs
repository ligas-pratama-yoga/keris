mod ast;
mod lexer;
mod parser;
mod renderer;

use std::fs;

use gtk4::prelude::*;

use crate::{lexer::KerisLexer, parser::KerisParser, renderer::WidgetRegistry};

fn main() {
    let content = fs::read_to_string("hello.keris").unwrap_or_else(|e| {
        eprintln!("Failed to read the file: {}", e);
        String::new()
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

    let registry = WidgetRegistry::new();

    let app = libadwaita::Application::builder()
        .application_id("com.example.Keris")
        .build();

    app.connect_activate(move |app| {
        match registry.build_window(app, &doc) {
            Ok(window) => window.present(),
            Err(e) => eprintln!("Render error: {}", e),
        }
    });

    app.run();
}
