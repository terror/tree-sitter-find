use super::*;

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
  Literal(String),
  Union(Vec<Expression>),
  Wildcard,
}

impl Expression {
  pub(crate) fn matches(&self, path: &[Node]) -> bool {
    let Some((node, ancestors)) = path.split_last() else {
      return false;
    };

    match self {
      Self::Child { child, parent } => {
        child.matches(path) && parent.matches(ancestors)
      }
      Self::Current => ancestors.is_empty(),
      Self::Descendant {
        ancestor,
        descendant,
      } => {
        descendant.matches(path)
          && (1..path.len()).any(|end| ancestor.matches(&path[..end]))
      }
      Self::Kind(kind) => node.is_named() && node.kind() == kind,
      Self::Literal(literal) => !node.is_named() && node.kind() == literal,
      Self::Union(expressions) => expressions
        .iter()
        .any(|expression| expression.matches(path)),
      Self::Wildcard => node.is_named(),
    }
  }
}
