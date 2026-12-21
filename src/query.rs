use {
  crate::{
    Error, Result, expression::Expression, lexer::Lexer, matches::Matches,
    parser::Parser,
  },
  std::str::FromStr,
  tree_sitter::Node,
};

#[derive(Clone, Debug, PartialEq)]
#[must_use]
/// A parsed tree-sitter-find query that can be reused across syntax trees.
pub struct Query {
  expression: Expression,
}

impl Query {
  pub(crate) fn matches<'query, 'tree>(
    &'query self,
    node: Node<'tree>,
  ) -> Matches<'query, 'tree> {
    Matches::new(node, &self.expression)
  }

  /// Parses query source into a reusable query.
  ///
  /// # Errors
  ///
  /// Returns an error when `input` contains invalid query syntax.
  pub fn parse(input: &str) -> Result<Self> {
    Ok(Self {
      expression: Parser::parse(Lexer::lex(input)?)?,
    })
  }
}

impl FromStr for Query {
  type Err = Error;

  fn from_str(input: &str) -> Result<Self> {
    Self::parse(input)
  }
}
