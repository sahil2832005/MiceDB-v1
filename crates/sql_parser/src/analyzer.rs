//! SQL Semantic Analyzer module
//! Responsible for validating SQL statements and providing error messages with suggestions

use crate::*;

/// Analyze a SQL statement for semantic correctness
pub fn analyze_sql(stmt: &SqlStatement) -> Result<(), String> {
    let analyzer = Analyzer::new();
    match analyzer.analyze(stmt) {
        Ok(()) => Ok(()),
        Err(e) => {
            // Create a helpful error message with suggestions
            let suggestion = analyzer.suggest_correction(&e);
            let error = SqlError {
                message: e,
                suggestion,
                position: None, // Semantic errors don't have positions
            };
            Err(error.to_string())
        }
    }
}

pub struct Analyzer {
    // This would store schema information in a real implementation
}

impl Analyzer {
    pub fn new() -> Self {
        Self {}
    }
    
    pub fn analyze(&self, stmt: &SqlStatement) -> Result<(), String> {
        match stmt {
            SqlStatement::Select { columns, table, joins, where_clause, group_by, limit } => {
                self.analyze_select(columns, table, joins, where_clause, group_by, limit)
            },
            SqlStatement::Insert { table, columns, values } => {
                self.analyze_insert(table, columns, values)
            },
            SqlStatement::Update { table, assignments, where_clause } => {
                self.analyze_update(table, assignments, where_clause)
            },
            SqlStatement::Delete { table, where_clause } => {
                self.analyze_delete(table, where_clause)
            },
            SqlStatement::CreateTable { name, columns } => {
                self.analyze_create_table(name, columns)
            },
        }
    }
    
    fn analyze_select(
        &self,
        columns: &[String],
        table: &str,
        joins: &[JoinClause],
        where_clause: &Option<WhereClause>,
        group_by: &Option<Vec<String>>,
        _limit: &Option<usize>,
    ) -> Result<(), String> {
        // Check if table exists (would require schema information)
        
        // Check if columns exist in the table
        if columns.contains(&"*".to_string()) {
            // Wildcard is always valid
        } else {
            // Would check each column against schema
        }
        
        // Check joins
        for _join in joins {
            // Check if join table exists
            // Check if join columns exist
        }
        
        // Check where clause
        if let Some(where_clause) = where_clause {
            self.analyze_condition(&where_clause.condition, table, joins)?;
        }
        
        // Check group by
        if let Some(group_by_columns) = group_by {
            // Check if group by columns exist in the table or are aggregates
            for column in group_by_columns {
                if !columns.contains(column) && column != "*" {
                    return Err(format!("Column '{}' in GROUP BY not in select list", column));
                }
            }
        }
        
        Ok(())
    }
    
    fn analyze_insert(
        &self,
        _table: &str,
        columns: &[String],
        values: &[SqlValue],
    ) -> Result<(), String> {
        // Check if table exists
        
        // Check if columns exist in the table
        
        // Check if number of columns matches number of values
        if columns.len() != values.len() {
            return Err(format!(
                "Column count ({}) doesn't match value count ({})", 
                columns.len(), 
                values.len()
            ));
        }
        
        // Check if values have correct types for columns
        
        Ok(())
    }
    
    fn analyze_update(
        &self,
        _table: &str,
        _assignments: &[(String, SqlValue)],
        where_clause: &Option<WhereClause>,
    ) -> Result<(), String> {
        // Check if table exists
        
        // Check if columns in assignments exist
        
        // Check if values have correct types
        
        // Check where clause
        if let Some(where_clause) = where_clause {
            self.analyze_condition(&where_clause.condition, _table, &[])?;
        } else {
            // Warning: UPDATE without WHERE clause
            println!("Warning: UPDATE without WHERE clause will update all rows");
        }
        
        Ok(())
    }
    
    fn analyze_delete(
        &self,
        _table: &str,
        where_clause: &Option<WhereClause>,
    ) -> Result<(), String> {
        // Check if table exists
        
        // Check where clause
        if let Some(where_clause) = where_clause {
            self.analyze_condition(&where_clause.condition, _table, &[])?;
        } else {
            // Warning: DELETE without WHERE clause
            println!("Warning: DELETE without WHERE clause will delete all rows");
        }
        
        Ok(())
    }
    
    fn analyze_create_table(
        &self,
        _name: &str,
        columns: &[ColumnDef],
    ) -> Result<(), String> {
        // Check if table already exists
        
        // Check for duplicate column names
        let mut column_names = std::collections::HashSet::new();
        for column in columns {
            if !column_names.insert(&column.name) {
                return Err(format!("Duplicate column name: {}", column.name));
            }
        }
        
        Ok(())
    }
    
    fn analyze_condition(
        &self,
        condition: &Condition,
        _table: &str,
        _joins: &[JoinClause],
    ) -> Result<(), String> {
        match condition {
            Condition::Comparison { left: _, op: _, right } => {
                // Check if column exists
                
                // Check if value type is compatible with column type
                match right {
                    SqlValue::Parameter(_) => {
                        // Parameters are checked at execution time
                    },
                    _ => {
                        // Would check type compatibility
                    }
                }
            },
            Condition::And(left, right) | Condition::Or(left, right) => {
                self.analyze_condition(left, _table, _joins)?;
                self.analyze_condition(right, _table, _joins)?;
            },
            // The Not variant doesn't exist in the current Condition enum
            // We'll handle other conditions for now
            // Condition::Not(inner) => {
            //     self.analyze_condition(inner, _table, _joins)?;
            // },
        }
        
        Ok(())
    }
    
    // Helper method to suggest corrections for common errors
    pub fn suggest_correction(&self, error: &str) -> Option<String> {
        if error.contains("Column") && error.contains("not found") {
            // Extract column name from error
            let parts: Vec<&str> = error.split('\'').collect();
            if parts.len() >= 2 {
                let _column = parts[1];
                // In a real implementation, we would look up similar column names
                return Some(format!("Did you mean one of these columns: [similar columns]?"));
            }
        } else if error.contains("Table") && error.contains("not found") {
            // Extract table name from error
            let parts: Vec<&str> = error.split('\'').collect();
            if parts.len() >= 2 {
                let _table = parts[1];
                // In a real implementation, we would look up similar table names
                return Some(format!("Did you mean one of these tables: [similar tables]?"));
            }
        } else if error.contains("syntax error") {
            return Some("Check your SQL syntax and ensure all keywords are spelled correctly.".to_string());
        }
        
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_analyze_select() {
        let stmt = SqlStatement::Select {
            columns: vec!["id".to_string(), "name".to_string()],
            table: "users".to_string(),
            joins: vec![],
            where_clause: None,
            group_by: None,
            limit: None,
        };
        
        let analyzer = Analyzer::new();
        let result = analyzer.analyze(&stmt);
        
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_analyze_group_by() {
        let stmt = SqlStatement::Select {
            columns: vec!["department".to_string(), "COUNT(*)".to_string()],
            table: "employees".to_string(),
            joins: vec![],
            where_clause: None,
            group_by: Some(vec!["department".to_string()]),
            limit: None,
        };
        
        let analyzer = Analyzer::new();
        let result = analyzer.analyze(&stmt);
        
        assert!(result.is_ok());
    }
    
    #[test]
    fn test_analyze_update_without_where() {
        let stmt = SqlStatement::Update {
            table: "users".to_string(),
            assignments: vec![("name".to_string(), SqlValue::String("John".to_string()))],
            where_clause: None,
        };
        
        let analyzer = Analyzer::new();
        let result = analyzer.analyze(&stmt);
        
        // Should pass but with a warning (which we can't test directly)
        assert!(result.is_ok());
    }
}