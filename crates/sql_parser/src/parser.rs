//! SQL Parser module
//! Responsible for parsing tokens into an Abstract Syntax Tree (AST)

use crate::lexer::{Lexer, Token};
use crate::*;

/// Parse a SQL statement string into an AST
pub fn parse_sql(input: &str) -> Result<SqlStatement, String> {
    // First, tokenize the input
    let mut lexer = Lexer::new(input);
    let tokens = match lexer.tokenize() {
        Ok(tokens) => tokens,
        Err(e) => {
            // Create a helpful error message
            let error = SqlError {
                message: e.clone(),
                suggestion: suggest_lexer_correction(&e),
                position: find_error_position(input, &e),
            };
            return Err(error.to_string());
        }
    };
    
    // Then parse the tokens into an AST
    let parser = Parser::new(tokens);
    match parser.parse() {
        Ok(stmt) => Ok(stmt),
        Err(e) => {
            // Create a helpful error message
            let error = SqlError {
                message: e.clone(),
                suggestion: suggest_parser_correction(&e),
                position: find_error_position(input, &e),
            };
            Err(error.to_string())
        }
    }
}

/// Find the position of an error in the input string
fn find_error_position(input: &str, error: &str) -> Option<usize> {
    // Extract position information from error message if available
    // This is a simplified implementation
    if error.contains("at line") {
        let parts: Vec<&str> = error.split("at line").collect();
        if parts.len() > 1 {
            let line_parts: Vec<&str> = parts[1].split("column").collect();
            if line_parts.len() > 1 {
                let line = line_parts[0].trim().parse::<usize>().ok()?;
                let column = line_parts[1].trim().parse::<usize>().ok()?;
                
                // Calculate position from line and column
                let mut current_line = 1;
                let mut current_column = 1;
                
                for (i, c) in input.chars().enumerate() {
                    if current_line == line && current_column == column {
                        return Some(i);
                    }
                    
                    if c == '\n' {
                        current_line += 1;
                        current_column = 1;
                    } else {
                        current_column += 1;
                    }
                }
            }
        }
    }
    
    None
}

/// Suggest corrections for lexer errors
fn suggest_lexer_correction(error: &str) -> Option<String> {
    if error.contains("Unexpected character") {
        return Some("Check for invalid characters in your SQL statement.".to_string());
    } else if error.contains("Unterminated string") {
        return Some("Make sure all string literals are properly closed with matching quotes.".to_string());
    } else if error.contains("Unterminated quoted identifier") {
        return Some("Make sure all quoted identifiers are properly closed with backticks.".to_string());
    }
    
    None
}

/// Suggest corrections for parser errors
fn suggest_parser_correction(error: &str) -> Option<String> {
    if error.contains("Expected 'SELECT'") {
        return Some("SQL statements must begin with a valid keyword like SELECT, INSERT, UPDATE, DELETE, or CREATE.".to_string());
    } else if error.contains("Expected 'FROM'") {
        return Some("SELECT statements require a FROM clause specifying the table to query.".to_string());
    } else if error.contains("Expected table name") {
        return Some("A table name must be provided after FROM, JOIN, INTO, or UPDATE keywords.".to_string());
    } else if error.contains("Expected column name") {
        return Some("Valid column names must be provided in SELECT, WHERE, GROUP BY, or JOIN conditions.".to_string());
    }
    
    None
}

pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0,
        }
    }
    
    pub fn parse(&self) -> Result<SqlStatement, String> {
        // For now, we'll delegate to the PEG parser in lib.rs
        // In a future implementation, this would be replaced with a proper recursive descent parser
        // Use the parse_sql function from lib.rs directly
        super::parse_sql(self.get_source())
    }
    
    fn get_source(&self) -> &str {
        // This is a temporary method to get the original source
        // In a real implementation, we would parse directly from tokens
        ""
    }
    
    // The following methods would be implemented for a full recursive descent parser
    
    fn peek(&self) -> &Token {
        if self.is_at_end() {
            &Token::EOF
        } else {
            &self.tokens[self.current]
        }
    }
    
    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }
    
    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }
    
    fn is_at_end(&self) -> bool {
        self.peek() == &Token::EOF
    }
    
    fn check(&self, token_type: &Token) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek() == token_type
        }
    }
    
    fn match_token(&mut self, token_types: &[Token]) -> bool {
        for token_type in token_types {
            if self.check(token_type) {
                self.advance();
                return true;
            }
        }
        false
    }
    
    fn consume(&mut self, token_type: &Token, message: &str) -> Result<&Token, String> {
        if self.check(token_type) {
            Ok(self.advance())
        } else {
            Err(format!("Parse error: {}", message))
        }
    }
    
    // Parsing methods for each statement type would go here
    // For example:
    
    fn parse_select_statement(&mut self) -> Result<SqlStatement, String> {
        // Consume SELECT keyword
        self.consume(&Token::Select, "Expected 'SELECT'")?;
        
        // Parse columns
        let columns = self.parse_column_list()?;
        
        // Consume FROM keyword
        self.consume(&Token::From, "Expected 'FROM' after select columns")?;
        
        // Parse table name
        let table = match self.advance() {
            Token::Identifier(name) => name.clone(),
            _ => return Err("Expected table name".to_string()),
        };
        
        // Parse optional JOIN clauses
        let mut joins = Vec::new();
        while self.match_token(&[Token::Join, Token::Inner, Token::Left, Token::Right, Token::Full]) {
            // If we matched Inner, Left, Right, or Full, we need to consume the JOIN keyword
            let join_type = match self.previous() {
                Token::Inner => JoinType::Inner,
                Token::Left => JoinType::Left,
                Token::Right => JoinType::Right,
                Token::Full => JoinType::Full,
                _ => JoinType::Inner, // Default for just JOIN
            };
            
            if self.previous() != &Token::Join {
                self.consume(&Token::Join, "Expected 'JOIN' after join type")?;
            }
            
            // Parse join table
            let join_table = match self.advance() {
                Token::Identifier(name) => name.clone(),
                _ => return Err("Expected table name after JOIN".to_string()),
            };
            
            // Consume ON keyword
            self.consume(&Token::On, "Expected 'ON' after join table")?;
            
            // Parse join condition
            let left = match self.advance() {
                Token::Identifier(name) => name.clone(),
                _ => return Err("Expected column name in join condition".to_string()),
            };
            
            self.consume(&Token::Equals, "Expected '=' in join condition")?;
            
            let right = match self.advance() {
                Token::Identifier(name) => name.clone(),
                _ => return Err("Expected column name in join condition".to_string()),
            };
            
            joins.push(JoinClause {
                join_type,
                table: join_table,
                condition: JoinCondition { left, right },
            });
        }
        
        // Parse optional WHERE clause
        let where_clause = if self.match_token(&[Token::Where]) {
            Some(self.parse_where_clause()?)
        } else {
            None
        };
        
        // Parse optional GROUP BY clause
        let group_by = if self.match_token(&[Token::Group]) {
            self.consume(&Token::By, "Expected 'BY' after 'GROUP'")?;
            Some(self.parse_column_list()?)
        } else {
            None
        };
        
        // Parse optional LIMIT clause
        let limit = if self.match_token(&[Token::Limit]) {
            match self.advance() {
                Token::IntegerLiteral(n) => Some(*n as usize),
                _ => return Err("Expected integer after LIMIT".to_string()),
            }
        } else {
            None
        };
        
        // Consume optional semicolon
        self.match_token(&[Token::Semicolon]);
        
        Ok(SqlStatement::Select {
            columns,
            table,
            joins,
            where_clause,
            group_by,
            limit,
        })
    }
    
    fn parse_column_list(&mut self) -> Result<Vec<String>, String> {
        // Implementation would go here
        Ok(vec!["*".to_string()])
    }
    
    fn parse_where_clause(&mut self) -> Result<WhereClause, String> {
        // Implementation would go here
        Err("Not implemented".to_string())
    }
}

#[cfg(test)]
mod tests {
    // Tests would use SqlStatement if implemented
    
    // Tests would go here
}