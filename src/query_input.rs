use {crate::*, std::borrow::Cow};

#[derive(Clone, Copy, Debug)]
enum QueryInputKind<'query> {
  Compiled(&'query Query),
  Source(&'query str),
}

#[derive(Clone, Copy, Debug)]
#[must_use]
/// Query input accepted by the methods on [`NodeExt`].
///
/// Values are created automatically from query source or a compiled
/// [`Query`].
pub struct QueryInput<'query> {
  kind: QueryInputKind<'query>,
}

impl<'query> QueryInput<'query> {
  #[track_caller]
  pub(crate) fn into_query(self) -> Cow<'query, Query> {
    match self.kind {
      QueryInputKind::Compiled(query) => Cow::Borrowed(query),
      QueryInputKind::Source(source) => match Query::parse(source) {
        Ok(query) => Cow::Owned(query),
        Err(error) => panic!("invalid query `{source}`: {error}"),
      },
    }
  }
}

impl<'query> From<&'query Query> for QueryInput<'query> {
  fn from(query: &'query Query) -> Self {
    Self {
      kind: QueryInputKind::Compiled(query),
    }
  }
}

impl<'query> From<&'query String> for QueryInput<'query> {
  fn from(query: &'query String) -> Self {
    Self {
      kind: QueryInputKind::Source(query),
    }
  }
}

impl<'query> From<&'query str> for QueryInput<'query> {
  fn from(query: &'query str) -> Self {
    Self {
      kind: QueryInputKind::Source(query),
    }
  }
}
