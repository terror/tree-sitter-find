#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
  Caret,
  Comma,
  Greater,
  Kind(String),
  LeftParen,
  Less,
  RightParen,
}
