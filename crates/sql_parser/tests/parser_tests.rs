// Use explicit imports to avoid ambiguity
use sql_parser::{SqlStatement, parse_sql, parse_and_analyze_sql, execute_sql};
use std::collections::HashMap;

#[test]
fn test_valid_select_queries() {
    // Simple SELECT
    let sql = "SELECT id, name FROM users;";
    assert!(parse_sql(sql).is_ok());
    
    // SELECT with WHERE
    let sql = "SELECT * FROM users WHERE age > 21;";
    assert!(parse_sql(sql).is_ok());
    
    // SELECT with JOIN
    let sql = "SELECT users.name, orders.id FROM users JOIN orders ON users.id = orders.user_id;";
    assert!(parse_sql(sql).is_ok());
    
    // SELECT with LEFT JOIN
    let sql = "SELECT users.name, orders.id FROM users LEFT JOIN orders ON users.id = orders.user_id;";
    assert!(parse_sql(sql).is_ok());
    
    // SELECT with GROUP BY
    let sql = "SELECT department, COUNT(*) FROM employees GROUP BY department;";
    assert!(parse_sql(sql).is_ok());
    
    // SELECT with LIMIT
    let sql = "SELECT * FROM users LIMIT 10;";
    assert!(parse_sql(sql).is_ok());
    
    // Complex SELECT
    let sql = "SELECT u.name, o.id, p.name FROM users u \
              LEFT JOIN orders o ON u.id = o.user_id \
              INNER JOIN products p ON o.product_id = p.id \
              WHERE u.active = TRUE \
              GROUP BY u.name \
              LIMIT 100;";
    assert!(parse_sql(sql).is_ok());
}

#[test]
fn test_valid_insert_queries() {
    // Simple INSERT
    let sql = "INSERT INTO users (id, name) VALUES (1, 'Alice');";
    assert!(parse_sql(sql).is_ok());
    
    // INSERT with multiple values
    let sql = "INSERT INTO users (id, name, age) VALUES (1, 'Alice', 30);";
    assert!(parse_sql(sql).is_ok());
    
    // INSERT with parameters
    let sql = "INSERT INTO users (id, name) VALUES (:id, :name);";
    assert!(parse_sql(sql).is_ok());
}

#[test]
fn test_valid_update_queries() {
    // Simple UPDATE
    let sql = "UPDATE users SET name = 'Bob' WHERE id = 1;";
    assert!(parse_sql(sql).is_ok());
    
    // UPDATE with multiple assignments
    let sql = "UPDATE users SET name = 'Bob', age = 25 WHERE id = 1;";
    assert!(parse_sql(sql).is_ok());
    
    // UPDATE with parameters
    let sql = "UPDATE users SET name = :name WHERE id = :id;";
    assert!(parse_sql(sql).is_ok());
}

#[test]
fn test_valid_delete_queries() {
    // Simple DELETE
    let sql = "DELETE FROM users WHERE id = 1;";
    assert!(parse_sql(sql).is_ok());
    
    // DELETE with complex condition
    let sql = "DELETE FROM users WHERE age > 30 AND status = 'inactive';";
    assert!(parse_sql(sql).is_ok());
    
    // DELETE with parameters
    let sql = "DELETE FROM users WHERE id = :id;";
    assert!(parse_sql(sql).is_ok());
}

#[test]
fn test_valid_create_table_queries() {
    // Simple CREATE TABLE
    let sql = "CREATE TABLE users (id INT PRIMARY KEY, name TEXT);";
    assert!(parse_sql(sql).is_ok());
    
    // CREATE TABLE with multiple columns
    let sql = "CREATE TABLE users (id INT PRIMARY KEY, name TEXT, age INT, email VARCHAR);";
    assert!(parse_sql(sql).is_ok());
}

#[test]
fn test_invalid_queries() {
    // Missing FROM clause
    let sql = "SELECT id, name;"; 
    assert!(parse_sql(sql).is_err());
    
    // Invalid column name
    let sql = "SELECT 123 FROM users;";
    assert!(parse_sql(sql).is_err());
    
    // Missing table name
    let sql = "SELECT * FROM;"; 
    assert!(parse_sql(sql).is_err());
    
    // Invalid WHERE clause
    let sql = "SELECT * FROM users WHERE;"; 
    println!("Testing SQL: '{}'", sql);
    let result = parse_sql(sql);
    println!("Result: {:?}", result);
    println!("SQL length: {}", sql.len());
    println!("SQL bytes: {:?}", sql.as_bytes());
    assert!(result.is_err());
    
    // Incomplete JOIN
    let sql = "SELECT * FROM users JOIN;"; 
    assert!(parse_sql(sql).is_err());
    
    // Missing values in INSERT
    let sql = "INSERT INTO users (id, name);"; 
    assert!(parse_sql(sql).is_err());
    
    // Missing SET in UPDATE
    let sql = "UPDATE users WHERE id = 1;"; 
    assert!(parse_sql(sql).is_err());
}

#[test]
fn test_parse_and_analyze() {
    // Valid query
    let sql = "SELECT id, name FROM users WHERE age > 21;";
    assert!(parse_and_analyze_sql(sql).is_ok());
    
    // Valid query with JOIN
    let sql = "SELECT users.name, orders.id FROM users JOIN orders ON users.id = orders.user_id;";
    assert!(parse_and_analyze_sql(sql).is_ok());
}

#[test]
fn test_execute_sql() {
    // Parse a simple query
    let sql = "SELECT id, name FROM users WHERE id = :user_id;";
    let stmt = parse_sql(sql).unwrap();
    
    // Execute with parameters
    let mut params = HashMap::new();
    params.insert("user_id".to_string(), "1".to_string());
    
    assert!(execute_sql(&stmt, &params).is_ok());
}