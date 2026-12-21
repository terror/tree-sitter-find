## tree-sitter-find

[![CI](https://github.com/terror/tree-sitter-find/actions/workflows/ci.yaml/badge.svg)](https://github.com/terror/tree-sitter-find/actions/workflows/ci.yaml)

**tree-sitter-find** is a query syntax for finding nodes in
[tree-sitter](https://tree-sitter.github.io/tree-sitter/) syntax trees.

The [`NodeExt`](https://github.com/terror/tree-sitter-find/blob/master/src/lib.rs)
trait adds three methods to
[`Node`](https://docs.rs/tree-sitter/latest/tree_sitter/struct.Node.html):

- `find` returns the first match
- `find_all` returns every match, in document order
- `ancestor` returns the nearest ancestor that matches

## Installation

You can add `tree-sitter-find` to your project using [cargo](https://doc.rust-lang.org/cargo/index.html),
the Rust package manager:

```
cargo add tree-sitter-find
```

## Usage

```rust
use {tree_sitter::Parser, tree_sitter_find::NodeExt};

let mut parser = Parser::new();

parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();

let source = "fn foo() {} fn bar() {}";

let tree = parser.parse(source, None).unwrap();

let root = tree.root_node();

let name = root.find("function_item > identifier").unwrap();

assert_eq!(&source[name.byte_range()], "foo");

assert_eq!(root.find_all("function_item").len(), 2);

assert_eq!(name.ancestor("function_item"), root.child(0));
```

These methods panic if the query is invalid. If a query isn't known ahead of
time, parse it with `Query::parse`, which returns a `Result`, and pass in the
parsed query.

## Syntax

| Query    | Matches                                         |
|----------|-------------------------------------------------|
| `a`      | named nodes of kind `a`                         |
| `'a'`    | anonymous nodes of kind `a`, also written `"a"` |
| `_`      | any named node                                  |
| `a b`    | `b` with an ancestor `a`                        |
| `a > b`  | `b` whose parent is `a`                         |
| `> a`    | `a` whose parent is the input node              |
| `a, b`   | `a` or `b`                                      |
| `(a, b)` | the same as `a, b`, for use in a larger query   |

The input node is searched along with its descendants, so calling
`find("function_item")` on a `function_item` returns that node.
