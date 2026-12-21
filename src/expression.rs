#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Expression {
  Child {
    child: Box<Expression>,
    parent: Box<Expression>,
  },
  Current,
  Descendant {
    ancestor: Box<Expression>,
    descendant: Box<Expression>,
  },
  Kind(String),
  Union(Vec<Expression>),
}
