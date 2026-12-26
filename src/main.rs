#[derive(PartialEq, Eq, Debug)]
enum TokenKind {
    CommentOpen,  // {{--
    CommentClose, // --}}
    CommentBody,  //
}

enum Mode {
    Text, // Might be the default?
    Comment,
}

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

fn main() {
    todo!();
}
