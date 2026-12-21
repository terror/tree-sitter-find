#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Token {
  Comma,
  Greater,
  Kind(String),
  LeftParen,
  Less,
  RightParen,
}
