use std::fs;

#[derive(PartialEq, Eq, Debug)]
enum TokenKind {
    Text,
    CommentOpen,  // {{--
    CommentClose, // --}}
    CommentBody,
    Eof, // All between CommentOpen and CommentClose
}

enum Mode {
    Text, // Might be the default?
    Comment,
}

#[derive(PartialEq, Eq, Debug)]
struct Token {
    kind: TokenKind,
    start: usize,
    end: usize,
}

struct KerisLexer {
    src: String,
    pos: usize,
    mode: Mode,
}

impl KerisLexer {
    pub fn new(src: &String) -> Self {
        let source = String::from(src);
        Self {
            src: source,
            pos: 0,
            mode: Mode::Text,
        }
    }
    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::<Token>::new();
        loop {
            let tok = self.next_token();
            let is_eof = tok.kind == TokenKind::Eof;
            tokens.push(tok);
            if is_eof {
                break;
            }
        }
        tokens
    }

    fn next_token(&mut self) -> Token {
        if self.pos >= self.src.len() {
            return Token {
                kind: TokenKind::Eof,
                start: self.src.len(),
                end: self.src.len(),
            };
        }

        match self.mode {
            Mode::Text => self.lex_text(),
            Mode::Comment => self.lex_comment(),
        }
    }

    fn lex_text(&mut self) -> Token {
        let rest = &self.src[self.pos..];

        if rest.starts_with("{{--") {
            let start_index = self.pos;
            self.pos += 4;
            self.mode = Mode::Comment;
            return Token {
                kind: TokenKind::CommentOpen,
                start: start_index,
                end: self.pos,
            };
        }

        // Find another {{--
        let next_comment = rest.find("{{--").unwrap_or(rest.len());
        let start = self.pos;
        self.pos += next_comment;

        Token {
            kind: TokenKind::Text,
            start,
            end: self.pos,
        }
    }

    fn lex_comment(&mut self) -> Token {
        let rest = &self.src[self.pos..];
        // Consume the close comment
        if rest.starts_with("--}}") {
            let start = self.pos;
            // Skip new line and probably a redundant text that come with new line
            self.pos += 5;
            self.mode = Mode::Text;
            return Token {
                kind: TokenKind::CommentClose,
                start,
                end: self.pos,
            };
        }

        // Consume the comment body
        let close_index = rest.find("--}}").unwrap_or(self.pos);
        let start = self.pos;
        self.pos += close_index;
        Token {
            kind: TokenKind::CommentBody,
            start,
            end: self.pos,
        }
    }
}

fn main() {
    let content = fs::read_to_string("hello.keris").unwrap_or_else(|e| {
        eprintln!("Failed to read the file: {}", e);
        "".into()
    });

    let mut lexer = KerisLexer::new(&content);
    let tokens = lexer.tokenize();
    dbg!("{}", tokens);
    // let content_str = content.as_str();
    // println!("Start : {}\nEnd : {}", tokens[0].start, tokens[5].end);
    // println!("Content: {}", &content_str[tokens[5].start..tokens[5].end]);
}
