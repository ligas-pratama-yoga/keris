use crate::{
    Token, TokenKind,
    ast::{Attribute, Document, Element, Node},
};

#[derive(Debug)]
pub struct ParseError {
    pub pos: usize,
    pub message: String,
}

pub struct KerisParser {
    src: String,
    tokens: Vec<Token>,
    cursor: usize,
}

impl KerisParser {
    fn peek(&mut self) -> &Token {
        self.tokens
            .get(self.cursor)
            .unwrap_or_else(|| self.tokens.last().expect("No Eof token founded!"))
    }

    fn bump(&mut self) -> Token {
        let token = self.tokens.get(self.cursor).cloned().unwrap_or(Token {
            kind: TokenKind::Eof,
            start: self.src.len(),
            end: self.src.len(),
        });

        if self.cursor < self.tokens.len() {
            self.cursor += 1;
        }

        token
    }

    pub fn slice(&mut self, token: &Token) -> &str {
        &self.src.as_str()[token.start..token.end]
    }
}

impl KerisParser {
    pub fn new(src: String, tokens: Vec<Token>) -> Self {
        Self {
            src,
            tokens,
            cursor: 0,
        }
    }

    pub fn parse_document(&mut self) -> Result<Document, Vec<ParseError>> {
        let mut nodes = Vec::<Node>::new();
        let mut errors = Vec::<ParseError>::new();

        loop {
            match self.peek().kind {
                TokenKind::Eof => break,
                TokenKind::TagOpenClose => {
                    let token = self.bump();
                    errors.push(ParseError {
                        pos: token.start,
                        message: format!("Unexpected closing tag {}", self.slice(&token)),
                    });
                    if self.peek().kind == TokenKind::TagClose {
                        self.bump();
                    }
                }
                _ => match self.parse_node() {
                    Ok(node) => nodes.push(node),
                    Err(err) => {
                        errors.push(err);
                        self.recover_to_next_boundary();
                    }
                },
            }
        }

        if errors.is_empty() {
            Ok(Document { nodes })
        } else {
            Err(errors)
        }
    }

    fn parse_node(&mut self) -> Result<Node, ParseError> {
        match self.peek().kind {
            TokenKind::CommentOpen => self.parse_comment().map(Node::Comment),
            TokenKind::TagOpen => self.parse_element().map(Node::Element),
            TokenKind::Text => {
                let token = self.bump();
                Ok(Node::Text(self.slice(&token).to_string()))
            }
            other => {
                let token = self.bump();
                Err(ParseError {
                    pos: token.start,
                    message: format!("Unexpected token {:?} at node level", other),
                })
            }
        }
    }

    fn parse_comment(&mut self) -> Result<String, ParseError> {
        self.bump();
        let body = if self.peek().kind == TokenKind::CommentBody {
            let token = self.bump();
            self.slice(&token).to_string()
        } else {
            "".into()
        };

        if self.peek().kind == TokenKind::CommentClose {
            self.bump();
        }

        Ok(body)
    }

    fn parse_element(&mut self) -> Result<Element, ParseError> {
        let open_tok = self.bump();
        let name = self.slice(&open_tok).trim_start_matches('<').to_string();

        let mut attrs = Vec::<Attribute>::new();
        while !matches!(self.peek().kind, TokenKind::TagClose | TokenKind::Eof) {
            if self.peek().kind != TokenKind::TagAttr {
                let bad = self.bump();
                return Err(ParseError {
                    pos: bad.start,
                    message: format!("Expected Tag Attribute, got {:?}", bad.kind),
                });
            }

            let attr_name_tok = self.bump();
            let attr_name = self.slice(&attr_name_tok).to_string();

            let value = if self.peek().kind == TokenKind::Eq {
                self.bump();
                // TODO: Change this, if the TagAttrValue change to QuoteOpen etc
                if self.peek().kind == TokenKind::TagAttrValue {
                    let val_tok = self.bump();
                    let raw = self.slice(&val_tok);
                    let unquoted = raw
                        .strip_prefix('"')
                        .and_then(|s| s.strip_suffix('"'))
                        .unwrap_or(raw);
                    Some(unquoted.to_string())
                } else {
                    return Err(ParseError {
                        pos: self.peek().start,
                        message: "Expected attribute value after '='".into(),
                    });
                }
            } else {
                None
            };

            attrs.push(Attribute {
                name: attr_name,
                value,
            });
        }

        if self.peek().kind == TokenKind::TagClose {
            self.bump();
        }

        let mut children = Vec::<Node>::new();
        loop {
            match self.peek().kind {
                TokenKind::Eof => {
                    return Err(ParseError {
                        pos: self.peek().start,
                        message: format!("Tag <{name}> not closed yet!"),
                    });
                }
                TokenKind::TagOpenClose => {
                    let close_tok = self.bump();
                    let close_name = self.slice(&close_tok).trim_start_matches("</").to_string();
                    if self.peek().kind == TokenKind::TagClose {
                        self.bump();
                    }
                    if close_name != name {
                        return Err(ParseError {
                            pos: close_tok.start,
                            message: format!("Couldn't find any close tag for <{name}>!"),
                        });
                    }
                    break;
                }
                _ => children.push(self.parse_node()?),
            }
        }

        Ok(Element {
            name,
            attrs,
            children,
        })
    }

    fn recover_to_next_boundary(&mut self) {
        while !matches!(
            self.peek().kind,
            TokenKind::TagOpen | TokenKind::TagOpenClose | TokenKind::CommentOpen | TokenKind::Eof
        ) {
            self.bump();
        }
    }
}

// Result should be:
// Document {
//     nodes: [
//         Comment {
//             text: " Keris' Comment ",
//             span: 0..24,
//         },
//         Element {
//             name: "AdwApplication",
//             attrs: [
//                 Attr { name: "title",  value: Static("Hello Keris!"), span: 41..61 },
//                 Attr { name: "valign", value: Static("center"),       span: 62..77 },
//             ],
//             children: [
//                 Element {
//                     name: "AdwText",
//                     attrs: [],
//                     children: [
//                         Text { value: "Hello Keris!", span: 90..102 },
//                     ],
//                 },
//             ],
//             span: 25..130,
//         },
//     ],
// }
