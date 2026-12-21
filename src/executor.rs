use super::*;

pub(crate) struct Executor;

#[derive(Clone, Copy)]
enum Scope {
  Descendants,
  DirectChildren,
  Inclusive,
}

impl Executor {
  pub(crate) fn execute<'a>(
    node: &Node<'a>,
    selector: &Expression,
  ) -> Vec<Node<'a>> {
    Self::execute_in(node, selector, Scope::Inclusive)
  }

  fn execute_in<'a>(
    node: &Node<'a>,
    selector: &Expression,
    scope: Scope,
  ) -> Vec<Node<'a>> {
    match selector {
      Expression::Child { parent, child } => {
        Self::child(node, parent, child, scope)
      }
      Expression::Current => vec![*node],
      Expression::Descendant {
        ancestor,
        descendant,
      } => Self::descendant(node, ancestor, descendant, scope),
      Expression::Kind(kind) => Self::kind(node, kind, scope),
      Expression::Union(selectors) => Self::union(node, selectors, scope),
    }
  }

  fn child<'a>(
    node: &Node<'a>,
    parent: &Expression,
    child: &Expression,
    scope: Scope,
  ) -> Vec<Node<'a>> {
    let mut results = Vec::new();

    let parent_matches = Self::execute_in(node, parent, scope);

    for parent_node in parent_matches {
      results.extend(Self::direct_children(&parent_node, child));
    }

    results
  }

  fn descendant<'a>(
    node: &Node<'a>,
    ancestor: &Expression,
    descendant: &Expression,
    scope: Scope,
  ) -> Vec<Node<'a>> {
    let mut results = Vec::new();

    let ancestor_matches = Self::execute_in(node, ancestor, scope);

    for ancestor_node in ancestor_matches {
      results.extend(Self::descendants(&ancestor_node, descendant));
    }

    results
  }

  fn kind<'a>(node: &Node<'a>, kind: &str, scope: Scope) -> Vec<Node<'a>> {
    let mut results = Vec::new();

    if matches!(scope, Scope::Inclusive) && node.kind() == kind {
      results.push(*node);
    }

    match scope {
      Scope::Descendants | Scope::Inclusive => {
        Self::traverse_children(node, &mut |child| {
          if child.kind() == kind {
            results.push(child);
          }
        });
      }
      Scope::DirectChildren => {
        for position in 0..node.child_count() {
          if let Some(child) = node.child(position)
            && child.kind() == kind
          {
            results.push(child);
          }
        }
      }
    }

    results
  }

  fn union<'a>(
    node: &Node<'a>,
    selectors: &[Expression],
    scope: Scope,
  ) -> Vec<Node<'a>> {
    let mut results = Vec::new();

    for selector in selectors {
      results.extend(Self::execute_in(node, selector, scope));
    }

    results
  }

  fn direct_children<'a>(
    node: &Node<'a>,
    selector: &Expression,
  ) -> Vec<Node<'a>> {
    Self::execute_in(node, selector, Scope::DirectChildren)
      .into_iter()
      .filter(|result| Self::in_scope(node, result, Scope::DirectChildren))
      .collect()
  }

  fn descendants<'a>(node: &Node<'a>, selector: &Expression) -> Vec<Node<'a>> {
    Self::execute_in(node, selector, Scope::Descendants)
      .into_iter()
      .filter(|result| Self::in_scope(node, result, Scope::Descendants))
      .collect()
  }

  fn in_scope(root: &Node, node: &Node, scope: Scope) -> bool {
    match scope {
      Scope::Descendants => Self::is_descendant(root, node),
      Scope::DirectChildren => node.parent() == Some(*root),
      Scope::Inclusive => true,
    }
  }

  fn is_descendant(ancestor: &Node, node: &Node) -> bool {
    let mut current = node.parent();

    while let Some(parent) = current {
      if parent == *ancestor {
        return true;
      }

      current = parent.parent();
    }

    false
  }

  fn traverse_children<'a, F>(node: &Node<'a>, callback: &mut F)
  where
    F: FnMut(Node<'a>),
  {
    for i in 0..node.child_count() {
      if let Some(child) = node.child(i) {
        callback(child);
        Self::traverse_children(&child, callback);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use {
    super::*,
    crate::{lexer::Lexer, parser::Parser},
    indoc::indoc,
    tree_sitter::Tree,
  };

  fn parse(query: &str) -> Expression {
    Parser::parse(Lexer::lex(query).unwrap()).unwrap()
  }

  fn tree(input: &str) -> Tree {
    let mut parser = tree_sitter::Parser::new();

    parser
      .set_language(&tree_sitter_rust::LANGUAGE.into())
      .unwrap();

    parser.parse(input, None).unwrap()
  }

  #[test]
  fn query_by_kind() {
    let program = indoc! {"
      fn main() {
        let x = 5;
        let y = 10;
        println!(\"{}\", x + y);
      }
    "};

    let tree = tree(program);

    let nodes = Executor::execute(&tree.root_node(), &parse("function_item"));

    assert_eq!(nodes.first().unwrap().start_byte(), 0);
  }

  #[test]
  fn query_descendant_excludes_ancestor() {
    let program = indoc! {"
      fn outer() {
        fn inner() {}
      }
    "};

    let tree = tree(program);

    let nodes = Executor::execute(
      &tree.root_node(),
      &parse("function_item function_item"),
    );

    assert_eq!(nodes.len(), 1);
    assert_eq!(
      nodes[0].utf8_text(program.as_bytes()).unwrap(),
      "fn inner() {}"
    );
  }

  #[test]
  fn query_descendant_scopes_hierarchical_selector() {
    let program = indoc! {"
      fn outer() {
        fn inner() {}
      }
    "};

    let tree = tree(program);
    let nodes = Executor::execute(
      &tree.root_node(),
      &parse("function_item (function_item > identifier)"),
    );

    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].utf8_text(program.as_bytes()).unwrap(), "inner");
  }

  #[test]
  fn query_child_with_implicit_current() {
    let program = indoc! {"
      fn main() {
        let x = 5;
      }
    "};

    let tree = tree(program);

    let block_nodes = Executor::execute(&tree.root_node(), &parse("block"));

    assert_eq!(block_nodes.len(), 1);

    let nodes = Executor::execute(
      block_nodes.first().unwrap(),
      &parse("> let_declaration"),
    );

    assert_eq!(nodes.len(), 1);

    assert_eq!(
      nodes[0].utf8_text(program.as_bytes()).unwrap(),
      "let x = 5;"
    );
  }

  #[test]
  fn query_union_preserves_selector_order() {
    let program = indoc! {"
      const VALUE: usize = 0;
      fn first() {}
      fn second() {}
    "};

    let tree = tree(program);

    let nodes =
      Executor::execute(&tree.root_node(), &parse("function_item, const_item"));

    assert_eq!(
      nodes.iter().map(Node::kind).collect::<Vec<_>>(),
      ["function_item", "function_item", "const_item"]
    );
  }
}
