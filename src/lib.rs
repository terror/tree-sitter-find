#![warn(missing_docs)]

//! A compact query language for finding nodes in tree-sitter syntax trees.
//!
//! [`NodeExt`] adds query methods to [`Node`]:
//!
//! ```
//! use {tree_sitter::Parser, tree_sitter_find::NodeExt};
//!
//! let mut parser = Parser::new();
//!
//! parser.set_language(&tree_sitter_rust::LANGUAGE.into()).unwrap();
//!
//! let source = "fn foo() {} fn bar() {}";
//!
//! let tree = parser.parse(source, None).unwrap();
//!
//! let root = tree.root_node();
//!
//! let name = root.find("function_item > identifier").unwrap();
//!
//! assert_eq!(&source[name.byte_range()], "foo");
//!
//! assert_eq!(root.find_all("function_item").len(), 2);
//!
//! assert_eq!(name.ancestor("function_item"), root.child(0));
//! ```
//!
//! # Syntax
//!
//! | Query    | Matches                                          |
//! |----------|--------------------------------------------------|
//! | `a`      | named nodes of kind `a`                          |
//! | `'a'`    | anonymous nodes of kind `a`, also written `"a"`  |
//! | `_`      | any named node                                   |
//! | `a b`    | `b` with an ancestor `a`                         |
//! | `a > b`  | `b` whose parent is `a`                          |
//! | `> a`    | `a` whose parent is the input node               |
//! | `a, b`   | `a` or `b`                                       |
//! | `(a, b)` | the same as `a, b`, for use in a larger query    |
//!
//! A query is tested against the input node and each of its descendants.
//! Matching nodes are returned once each, in document order. Ancestors of the
//! input node are not considered.
//!
//! A group is matched separately from the query around it, so in `a (b > c)`
//! only `c` has to be inside `a`.

use {
  expression::Expression,
  snafu::prelude::*,
  token::Token,
  tree_sitter::{Node, TreeCursor},
};

mod error;
mod expression;
mod lexer;
mod matches;
mod parser;
mod query;
mod query_input;
mod token;

#[cfg(test)]
#[doc(hidden)]
#[macro_export]
macro_rules! assert_matches {
  ($expression:expr, $( $pattern:pat_param )|+ $( if $guard:expr )? $(,)?) => {
    match $expression {
      $( $pattern )|+ $( if $guard )? => {}
      left => panic!(
        "assertion failed: (left ~= right)\n  left: `{:?}`\n right: `{}`",
        left,
        stringify!($($pattern)|+ $(if $guard)?)
      ),
    }
  }
}

pub use {error::Error, query::Query, query_input::QueryInput};

/// A result returned by `tree-sitter-find`.
pub type Result<T = (), E = error::Error> = std::result::Result<T, E>;

/// Adds query-based node discovery to tree-sitter nodes.
pub trait NodeExt<'tree> {
  /// Returns the nearest ancestor of this node that matches `query`.
  ///
  /// The node itself is not considered. A leading `>` in `query` refers to
  /// children of the root of the tree.
  ///
  /// # Panics
  ///
  /// Panics if `query` is source text that cannot be parsed.
  #[track_caller]
  fn ancestor<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Option<Node<'tree>>;

  /// Returns the first node that matches `query`, in document order.
  ///
  /// The query may be source text or a precompiled [`Query`]. Use
  /// [`Query::parse`] to handle errors in query source.
  ///
  /// # Panics
  ///
  /// Panics if `query` is source text that cannot be parsed.
  #[track_caller]
  fn find<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Option<Node<'tree>>;

  /// Returns every node that matches `query`, in document order.
  ///
  /// # Panics
  ///
  /// Panics if `query` is source text that cannot be parsed.
  #[track_caller]
  fn find_all<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Vec<Node<'tree>>;
}

impl<'tree> NodeExt<'tree> for Node<'tree> {
  fn ancestor<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Option<Node<'tree>> {
    query.into().into_query().ancestor(*self)
  }

  fn find<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Option<Node<'tree>> {
    query.into().into_query().matches(*self).next()
  }

  fn find_all<'query>(
    &self,
    query: impl Into<QueryInput<'query>>,
  ) -> Vec<Node<'tree>> {
    query.into().into_query().matches(*self).collect()
  }
}
