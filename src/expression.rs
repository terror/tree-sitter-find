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
  DirectChild(Box<Expression>),
  Kind(String),
  Parent {
    child: Box<Expression>,
    parent: Box<Expression>,
  },
  Union(Vec<Expression>),
}
