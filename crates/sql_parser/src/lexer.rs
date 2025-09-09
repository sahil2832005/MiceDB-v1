//! SQL Lexer module
//! Responsible for tokenizing SQL input into a stream of tokens

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    // Keywords
    Select,
    From,
    Where,
    Insert,
    Into,
    Values,
    Update,
    Set,
    Delete,
    Create,
    Table,
    And,
    Or,
    Not,
    Null,
    Primary,
    Key,
    Join,
    Inner,
    Left,
    Right,
    Full,
    On,
    Group,
    By,
    Limit,
    
    // Data types
    Int,
    Float,
    Varchar,
    Text,
    Boolean,
    Blob,
    Timestamp,
    
    // Literals
    Identifier(String),
    StringLiteral(String),
    IntegerLiteral(i64),
    FloatLiteral(f64),
    BooleanLiteral(bool),
    
    // Symbols
    Asterisk,        // *
    Comma,           // ,
    Semicolon,       // ;
    LeftParen,       // (
    RightParen,      // )
    Equals,          // =
    NotEquals,       // != or <>
    LessThan,        // <
    GreaterThan,     // >
    LessThanEquals,  // <=
    GreaterThanEquals, // >=
    Period,          // .
    Colon,           // :
    Question,        // ?
    
    // Special
    Parameter(String),
    Error(String),
    EOF,
}

pub struct Lexer {
    input: String,
    position: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.to_string(),
            position: 0,
            tokens: Vec::new(),
        }
    }
    
    /// Tokenize the input string into a vector of tokens
    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        while self.position < self.input.len() {
            let c = self.current_char();
            
            match c {
                ' ' | '\t' | '\n' | '\r' => self.advance(),
                '(' => self.add_token(Token::LeftParen),
                ')' => self.add_token(Token::RightParen),
                ',' => self.add_token(Token::Comma),
                ';' => self.add_token(Token::Semicolon),
                '*' => self.add_token(Token::Asterisk),
                '.' => self.add_token(Token::Period),
                ':' => self.tokenize_parameter(),
                '?' => self.add_token(Token::Question),
                '=' => self.add_token(Token::Equals),
                '!' => {
                    if self.peek() == '=' {
                        self.advance();
                        self.add_token(Token::NotEquals);
                    } else {
                        return Err(format!("Unexpected character: {}", c));
                    }
                },
                '<' => {
                    if self.peek() == '=' {
                        self.advance();
                        self.add_token(Token::LessThanEquals);
                    } else if self.peek() == '>' {
                        self.advance();
                        self.add_token(Token::NotEquals);
                    } else {
                        self.add_token(Token::LessThan);
                    }
                },
                '>' => {
                    if self.peek() == '=' {
                        self.advance();
                        self.add_token(Token::GreaterThanEquals);
                    } else {
                        self.add_token(Token::GreaterThan);
                    }
                },
                '\'' | '"' => self.tokenize_string(c),
                '0'..='9' => self.tokenize_number(),
                'a'..='z' | 'A'..='Z' | '_' => self.tokenize_identifier(),
                '`' => self.tokenize_quoted_identifier(),
                _ => return Err(format!("Unexpected character: {}", c)),
            }
        }
        
        self.tokens.push(Token::EOF);
        Ok(self.tokens.clone())
    }
    
    fn current_char(&self) -> char {
        self.input.chars().nth(self.position).unwrap()
    }
    
    fn peek(&self) -> char {
        if self.position + 1 >= self.input.len() {
            '\0'
        } else {
            self.input.chars().nth(self.position + 1).unwrap()
        }
    }
    
    fn advance(&mut self) {
        self.position += 1;
    }
    
    fn add_token(&mut self, token: Token) {
        self.tokens.push(token);
        self.advance();
    }
    
    fn tokenize_string(&mut self, quote: char) {
        self.advance(); // Skip the opening quote
        let start = self.position;
        
        while self.position < self.input.len() && self.current_char() != quote {
            self.advance();
        }
        
        if self.position >= self.input.len() {
            self.tokens.push(Token::Error("Unterminated string literal".to_string()));
            return;
        }
        
        let value = self.input[start..self.position].to_string();
        self.tokens.push(Token::StringLiteral(value));
        self.advance(); // Skip the closing quote
    }
    
    fn tokenize_number(&mut self) {
        let start = self.position;
        let mut is_float = false;
        
        while self.position < self.input.len() {
            let c = self.current_char();
            if c == '.' && !is_float {
                is_float = true;
            } else if !c.is_digit(10) && c != '.' {
                break;
            }
            self.advance();
        }
        
        let value = &self.input[start..self.position];
        
        if is_float {
            match value.parse::<f64>() {
                Ok(f) => self.tokens.push(Token::FloatLiteral(f)),
                Err(_) => self.tokens.push(Token::Error(format!("Invalid float literal: {}", value))),
            }
        } else {
            match value.parse::<i64>() {
                Ok(i) => self.tokens.push(Token::IntegerLiteral(i)),
                Err(_) => self.tokens.push(Token::Error(format!("Invalid integer literal: {}", value))),
            }
        }
    }
    
    fn tokenize_identifier(&mut self) {
        let start = self.position;
        
        while self.position < self.input.len() {
            let c = self.current_char();
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            self.advance();
        }
        
        let value = self.input[start..self.position].to_uppercase();
        
        // Check if it's a keyword
        let token = match value.as_str() {
            "SELECT" => Token::Select,
            "FROM" => Token::From,
            "WHERE" => Token::Where,
            "INSERT" => Token::Insert,
            "INTO" => Token::Into,
            "VALUES" => Token::Values,
            "UPDATE" => Token::Update,
            "SET" => Token::Set,
            "DELETE" => Token::Delete,
            "CREATE" => Token::Create,
            "TABLE" => Token::Table,
            "AND" => Token::And,
            "OR" => Token::Or,
            "NOT" => Token::Not,
            "NULL" => Token::Null,
            "PRIMARY" => Token::Primary,
            "KEY" => Token::Key,
            "INT" | "INTEGER" => Token::Int,
            "FLOAT" => Token::Float,
            "VARCHAR" => Token::Varchar,
            "TEXT" => Token::Text,
            "BOOLEAN" => Token::Boolean,
            "BLOB" => Token::Blob,
            "TIMESTAMP" => Token::Timestamp,
            "JOIN" => Token::Join,
            "INNER" => Token::Inner,
            "LEFT" => Token::Left,
            "RIGHT" => Token::Right,
            "FULL" => Token::Full,
            "ON" => Token::On,
            "GROUP" => Token::Group,
            "BY" => Token::By,
            "LIMIT" => Token::Limit,
            "TRUE" => Token::BooleanLiteral(true),
            "FALSE" => Token::BooleanLiteral(false),
            _ => Token::Identifier(self.input[start..self.position].to_string()),
        };
        
        self.tokens.push(token);
    }
    
    fn tokenize_quoted_identifier(&mut self) {
        self.advance(); // Skip the opening backtick
        let start = self.position;
        
        while self.position < self.input.len() && self.current_char() != '`' {
            self.advance();
        }
        
        if self.position >= self.input.len() {
            self.tokens.push(Token::Error("Unterminated quoted identifier".to_string()));
            return;
        }
        
        let value = self.input[start..self.position].to_string();
        self.tokens.push(Token::Identifier(value));
        self.advance(); // Skip the closing backtick
    }
    
    fn tokenize_parameter(&mut self) {
        self.advance(); // Skip the colon
        let start = self.position;
        
        while self.position < self.input.len() {
            let c = self.current_char();
            if !c.is_alphanumeric() && c != '_' {
                break;
            }
            self.advance();
        }
        
        if start == self.position {
            self.tokens.push(Token::Colon);
        } else {
            let value = self.input[start..self.position].to_string();
            self.tokens.push(Token::Parameter(value));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_tokenize_select() {
        let mut lexer = Lexer::new("SELECT id, name FROM users WHERE age > 18;");
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0], Token::Select);
        assert_eq!(tokens[1], Token::Identifier("id".to_string()));
        assert_eq!(tokens[2], Token::Comma);
        assert_eq!(tokens[3], Token::Identifier("name".to_string()));
        assert_eq!(tokens[4], Token::From);
        assert_eq!(tokens[5], Token::Identifier("users".to_string()));
        assert_eq!(tokens[6], Token::Where);
        assert_eq!(tokens[7], Token::Identifier("age".to_string()));
        assert_eq!(tokens[8], Token::GreaterThan);
        assert_eq!(tokens[9], Token::IntegerLiteral(18));
        assert_eq!(tokens[10], Token::Semicolon);
        assert_eq!(tokens[11], Token::EOF);
    }
    
    #[test]
    fn test_tokenize_join() {
        let mut lexer = Lexer::new("SELECT u.name FROM users u JOIN orders o ON u.id = o.user_id;");
        let tokens = lexer.tokenize().unwrap();
        
        assert_eq!(tokens[0], Token::Select);
        assert_eq!(tokens[1], Token::Identifier("u".to_string()));
        assert_eq!(tokens[2], Token::Period);
        assert_eq!(tokens[3], Token::Identifier("name".to_string()));
        assert_eq!(tokens[4], Token::From);
        assert_eq!(tokens[5], Token::Identifier("users".to_string()));
        assert_eq!(tokens[6], Token::Identifier("u".to_string()));
        assert_eq!(tokens[7], Token::Join);
        assert_eq!(tokens[8], Token::Identifier("orders".to_string()));
        assert_eq!(tokens[9], Token::Identifier("o".to_string()));
        assert_eq!(tokens[10], Token::On);
    }
    
    #[test]
    fn test_tokenize_parameters() {
        let mut lexer = Lexer::new("SELECT * FROM users WHERE id = :user_id;");
        let tokens = lexer.tokenize().unwrap();
        
        // Find the Parameter token in the tokens list
        let has_parameter = tokens.iter().any(|token| {
            if let Token::Parameter(param) = token {
                param == "user_id"
            } else {
                false
            }
        });
        
        assert!(has_parameter, "Expected to find Parameter token with value 'user_id'");
    }

}