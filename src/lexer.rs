use {
  super::*,
  std::{iter::Peekable, str::CharIndices},
};

#[derive(Debug)]
pub(crate) struct Lexer<'a> {
  characters: Peekable<CharIndices<'a>>,
  input_length: usize,
}

impl<'a> Lexer<'a> {
  pub(crate) fn new(input: &'a str) -> Self {
    Self {
      characters: input.char_indices().peekable(),
      input_length: input.len(),
    }
  }

  fn advance(&mut self) -> Option<char> {
    self.characters.next().map(|(_, character)| character)
  }

  fn character(&mut self) -> Option<char> {
    self.characters.peek().map(|(_, character)| *character)
  }

  fn position(&mut self) -> usize {
    self
      .characters
      .peek()
      .map_or(self.input_length, |(position, _)| *position)
  }

  pub(crate) fn lex(input: &'a str) -> Result<Vec<Token>> {
    let mut lexer = Self::new(input);

    let mut tokens = Vec::new();

    while lexer.character().is_some() {
      lexer.skip_whitespace();

      if let Some(character) = lexer.character() {
        match character {
          '(' => {
            lexer.advance();
            tokens.push(Token::LeftParen);
          }
          ')' => {
            lexer.advance();
            tokens.push(Token::RightParen);
          }
          ',' => {
            lexer.advance();
            tokens.push(Token::Comma);
          }
          '>' => {
            lexer.advance();
            tokens.push(Token::Greater);
          }
          '"' | '\'' => {
            lexer.advance();
            tokens.push(Token::Literal(lexer.lex_literal(character)?));
          }
          character if character.is_alphabetic() || character == '_' => {
            tokens.push(Token::Kind(lexer.lex_identifier()));
          }
          _ => {
            return Err(Error::UnexpectedCharacter {
              character,
              position: lexer.position(),
            });
          }
        }
      }
    }

    Ok(tokens)
  }

  fn lex_identifier(&mut self) -> String {
    let mut result = String::new();

    while let Some(character) = self.character() {
      if character.is_alphanumeric() || character == '_' {
        result.push(character);
        self.advance();
      } else {
        break;
      }
    }

    result
  }

  fn lex_literal(&mut self, quote: char) -> Result<String> {
    let mut result = String::new();

    while let Some(character) = self.advance() {
      if character == quote {
        return Ok(result);
      }

      result.push(character);
    }

    Err(Error::UnexpectedEnd)
  }

  fn skip_whitespace(&mut self) {
    while let Some(character) = self.character() {
      if character.is_whitespace() {
        self.advance();
      } else {
        break;
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn basic_tokens() {
    assert_eq!(
      Lexer::lex("(recipe > identifier)").unwrap(),
      vec![
        Token::LeftParen,
        Token::Kind("recipe".to_string()),
        Token::Greater,
        Token::Kind("identifier".to_string()),
        Token::RightParen,
      ]
    );
  }

  #[test]
  fn literal() {
    #[track_caller]
    fn case(input: &str, expected: &str) {
      assert_eq!(
        Lexer::lex(input).unwrap(),
        [Token::Literal(expected.to_string())],
      );
    }

    case("'foo'", "foo");
    case("\"foo\"", "foo");
    case("'\"'", "\"");
    case("\"'\"", "'");
    case("' > '", " > ");
  }

  #[test]
  fn unterminated_literal() {
    assert_matches!(Lexer::lex("'foo\""), Err(Error::UnexpectedEnd));
  }

  #[test]
  fn unexpected_character() {
    assert_matches!(
      Lexer::lex("recipe!").unwrap_err(),
      Error::UnexpectedCharacter {
        character: '!',
        position: 6,
      }
    );
  }

  #[test]
  fn unexpected_character_position_is_a_byte_offset() {
    assert_matches!(
      Lexer::lex("é!").unwrap_err(),
      Error::UnexpectedCharacter {
        character: '!',
        position: 2,
      }
    );
  }
}
