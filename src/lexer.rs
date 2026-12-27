#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum TokenKind {
    Text,
    CommentOpen,  // {{--
    CommentClose, // --}}
    CommentBody,  // All between CommentOpen and CommentClose
    TagOpen,      // <Name
        TagClose,      // >
    TagSelfClose,  // />
    TagOpenClose, // </Name
    TagAttr,      // All hail to the attribute
    TagAttrValue, // Its the attribute value
    Eq,           // Equal sign
    Eof,          // End of file
}

enum Mode {
    Text, // Might be the default? Yeah, it is
    Tag,
    Comment,
}

#[derive(PartialEq, Eq, Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub start: usize,
    pub end: usize,
}

pub struct KerisLexer {
    src: String,
    pos: usize,
    mode: Mode,
}

// TODO: Change TagAttrValue to be lex to quote open, quote close, etc
impl KerisLexer {
    // i think i need to make it string slice with some lifetime
    pub fn new(src: &str) -> Self {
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
            Mode::Tag => self.lex_tag(),
        }
    }

    fn lex_text(&mut self) -> Token {
        loop {
            if self.pos >= self.src.len() {
                return Token {
                    kind: TokenKind::Eof,
                    start: self.src.len(),
                    end: self.src.len(),
                };
            }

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

            if rest.starts_with("</") {
                let start_index = self.pos;
                self.pos += 2;
                self.consume_tag_name();
                self.mode = Mode::Tag;
                return Token {
                    kind: TokenKind::TagOpenClose,
                    start: start_index,
                    end: self.pos,
                };
            }

            if rest.starts_with('<') {
                let start_index = self.pos;
                self.pos += 1;
                self.consume_tag_name();
                self.mode = Mode::Tag;
                return Token {
                    kind: TokenKind::TagOpen,
                    start: start_index,
                    end: self.pos,
                };
            }

            // Find another comment or tag
            let next_comment = rest.find("{{--").unwrap_or(rest.len());
            let next_tag = rest.find('<').unwrap_or(rest.len());
            let step = next_comment.min(next_tag).max(1);
            let start = self.pos;
            self.pos += step;
            let slice = &self.src[start..self.pos];

            if slice.trim().is_empty() {
                continue;
            }

            return Token {
                kind: TokenKind::Text,
                start,
                end: self.pos,
            };
        }
    }

    fn lex_comment(&mut self) -> Token {
        let rest = &self.src[self.pos..];
        // Consume the close comment
        if rest.starts_with("--}}") {
            let start = self.pos;

            self.pos += 4;
            self.mode = Mode::Text;
            return Token {
                kind: TokenKind::CommentClose,
                start,
                end: self.pos,
            };
        }

        // Consume the comment body
        let close_comment_index = rest.find("--}}").unwrap_or(rest.len());
        let start = self.pos;
        self.pos += close_comment_index;
        Token {
            kind: TokenKind::CommentBody,
            start,
            end: self.pos,
        }
    }

    fn lex_tag(&mut self) -> Token {
        if self.pos >= self.src.len() {
            return Token {
                kind: TokenKind::Eof,
                start: self.src.len(),
                end: self.src.len(),
            };
        }

        self.skip_ascii_whitespace();
        let rest = &self.src[self.pos..];

        if rest.starts_with("/>") {
            let start_index = self.pos;
            self.pos += 2;
            self.mode = Mode::Text;
            return Token {
                kind: TokenKind::TagSelfClose,
                start: start_index,
                end: self.pos,
            };
        }

        if rest.starts_with(">") {
            let start_index = self.pos;
            self.pos += 1;
            self.mode = Mode::Text;
            return Token {
                kind: TokenKind::TagClose,
                start: start_index,
                end: self.pos,
            };
        }

        if rest.starts_with('"') || rest.starts_with('\'') {
            let quote = rest.chars().next().unwrap();
            let start_index = self.pos;
            let after = &self.src[self.pos + quote.len_utf8()..];
            match after.find(quote) {
                Some(i) => {
                    self.pos = self.pos + quote.len_utf8() + i + quote.len_utf8();
                }
                None => {
                    self.pos = self.src.len();
                }
            }
            return Token {
                kind: TokenKind::TagAttrValue,
                start: start_index,
                end: self.pos,
            };
        }

        if rest.starts_with("=") {
            let start_index = self.pos;
            self.pos += 1;
            return Token {
                kind: TokenKind::Eq,
                start: start_index,
                end: self.pos,
            };
        }
        // Lexing the tag attribute
        let start = self.pos;
        while self.pos < self.src.len() {
            let b = self.src.as_bytes()[self.pos];
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b':') {
                self.pos += 1;
            } else {
                break;
            }
        }

        if self.pos == start {
            // Unknown character: skip it to avoid an infinite loop.
            if let Some(c) = rest.chars().next() {
                self.pos += c.len_utf8();
            } else {
                self.pos = self.src.len();
            }
            return self.next_token();
        }

        Token {
            kind: TokenKind::TagAttr,
            start,
            end: self.pos,
        }
    }

    fn consume_tag_name(&mut self) {
        while self.pos < self.src.len() {
            let b = self.src.as_bytes()[self.pos];
            if b.is_ascii_alphanumeric() || matches!(b, b':' | b'.') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn skip_ascii_whitespace(&mut self) {
        while self.pos < self.src.len() && self.src.as_bytes()[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }
}
