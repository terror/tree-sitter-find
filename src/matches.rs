use super::*;

pub(crate) struct Matches<'query, 'tree> {
  cursor: TreeCursor<'tree>,
  expression: &'query Expression,
  path: Vec<Node<'tree>>,
}

impl<'query, 'tree> Matches<'query, 'tree> {
  fn advance(&mut self) {
    if self.cursor.goto_first_child() {
      self.path.push(self.cursor.node());
      return;
    }

    while self.path.pop().is_some() {
      if self.cursor.goto_next_sibling() {
        self.path.push(self.cursor.node());
        return;
      }

      self.cursor.goto_parent();
    }
  }

  pub(crate) fn new(node: Node<'tree>, expression: &'query Expression) -> Self {
    Self {
      cursor: node.walk(),
      expression,
      path: vec![node],
    }
  }
}

impl<'tree> Iterator for Matches<'_, 'tree> {
  type Item = Node<'tree>;

  fn next(&mut self) -> Option<Self::Item> {
    while let Some(node) = self.path.last().copied() {
      let matches = self.expression.matches(&self.path);

      self.advance();

      if matches {
        return Some(node);
      }
    }

    None
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    crate::{lexer::Lexer, parser::Parser},
    tree_sitter::Tree,
  };

  fn matches<'a>(node: Node, input: &'a str, query: &str) -> Vec<&'a str> {
    let expression = Parser::parse(Lexer::lex(query).unwrap()).unwrap();

    Matches::new(node, &expression)
      .map(|node| &input[node.byte_range()])
      .collect()
  }

  fn tree(input: &str) -> Tree {
    let mut parser = tree_sitter::Parser::new();

    parser
      .set_language(&tree_sitter_rust::LANGUAGE.into())
      .unwrap();

    parser.parse(input, None).unwrap()
  }

  #[test]
  fn root() {
    #[track_caller]
    fn case(input: &str, query: &str, expected: &[&str]) {
      assert_eq!(matches(tree(input).root_node(), input, query), expected);
    }

    let nested = "fn foo() { fn bar() {} }";

    case(nested, "identifier", &["foo", "bar"]);
    case(nested, "struct_item", &[]);
    case(nested, "function_item > identifier", &["foo", "bar"]);
    case(nested, "function_item identifier", &["foo", "bar"]);
    case(nested, "function_item function_item", &["fn bar() {}"]);
    case(nested, "function_item block identifier", &["bar"]);
    case(nested, "function_item (block identifier)", &["bar"]);
    case(nested, "source_file > identifier", &[]);
    case(nested, "> function_item", &[nested]);
    case(nested, "> function_item > identifier", &["foo"]);

    let siblings = "const FOO: () = (); fn bar() {}";

    case(
      siblings,
      "function_item, const_item",
      &["const FOO: () = ();", "fn bar() {}"],
    );

    case(
      siblings,
      "(function_item, const_item) > identifier",
      &["FOO", "bar"],
    );

    case(siblings, "identifier, identifier", &["FOO", "bar"]);
    case(siblings, "function_item > _", &["bar", "()", "{}"]);
    case(siblings, "_ > const_item > identifier", &["FOO"]);

    case(
      "fn foo() {}",
      "source_file, function_item",
      &["fn foo() {}", "fn foo() {}"],
    );

    let fragment = "macro_rules! foo { ($bar:block) => {}; }";

    case(fragment, "block", &[]);
    case(fragment, "'block'", &["block"]);
    case(fragment, "macro_definition > ';'", &[";"]);
    case(fragment, "';' > identifier", &[]);
  }

  #[test]
  fn subtree() {
    #[track_caller]
    fn case(query: &str, expected: &[&str]) {
      let input = "fn foo() {} fn bar() {}";

      assert_eq!(
        matches(tree(input).root_node().child(0).unwrap(), input, query),
        expected,
      );
    }

    case("function_item", &["fn foo() {}"]);
    case("identifier", &["foo"]);
    case("source_file > function_item", &[]);
    case("> function_item", &[]);
    case("> identifier", &["foo"]);
  }

  #[test]
  fn deeply_nested() {
    let input =
      format!("fn foo() {{ {}bar{} }}", "(".repeat(4096), ")".repeat(4096));

    assert_eq!(
      matches(tree(&input).root_node(), &input, "identifier"),
      ["foo", "bar"],
    );
  }
}
