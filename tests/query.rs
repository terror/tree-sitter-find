use {
  tree_sitter::{Parser, Tree},
  tree_sitter_find::{NodeExt, Query},
};

fn tree(input: &str) -> Tree {
  let mut parser = Parser::new();

  parser
    .set_language(&tree_sitter_rust::LANGUAGE.into())
    .unwrap();

  parser.parse(input, None).unwrap()
}

#[test]
fn ancestor() {
  #[track_caller]
  fn case(query: &str, expected: Option<&str>) {
    let input = "fn foo() { fn bar() {} }";

    assert_eq!(
      tree(input)
        .root_node()
        .find("block identifier")
        .unwrap()
        .ancestor(query)
        .map(|node| &input[node.byte_range()]),
      expected,
    );
  }

  case("_", Some("fn bar() {}"));
  case("block, function_item", Some("fn bar() {}"));
  case(
    "source_file > function_item",
    Some("fn foo() { fn bar() {} }"),
  );
  case("identifier", None);
}

#[test]
fn compiled_query_can_be_reused() {
  let query = "function_item".parse::<Query>().unwrap();

  for input in ["fn foo() {}", "fn bar() {}"] {
    let tree = tree(input);

    let node = tree.root_node().find(&query).unwrap();

    assert_eq!(&input[node.byte_range()], input);
  }
}

#[test]
fn find() {
  #[track_caller]
  fn case(query: &str, expected: Option<&str>) {
    let input = "fn foo() {} fn bar() {}";

    assert_eq!(
      tree(input)
        .root_node()
        .find(query)
        .map(|node| &input[node.byte_range()]),
      expected,
    );
  }

  case("identifier", Some("foo"));
  case("struct_item", None);
}

#[test]
fn find_all() {
  let input = "fn foo() {} fn bar() {}";

  assert_eq!(
    tree(input)
      .root_node()
      .find_all("identifier")
      .into_iter()
      .map(|node| &input[node.byte_range()])
      .collect::<Vec<&str>>(),
    ["foo", "bar"],
  );
}

#[test]
#[should_panic(expected = "invalid query `foo >`: unexpected end of input")]
fn invalid_query_source() {
  tree("").root_node().find("foo >");
}
