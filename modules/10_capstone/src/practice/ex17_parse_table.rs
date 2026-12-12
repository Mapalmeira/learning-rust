use std::fmt;

/// One row of a people table.
#[derive(Debug, PartialEq)]
pub struct Person {
    pub name: String,
    pub age: u8,
    pub city: String,
}

/// A problem in one line of the table. Lines are numbered from 1.
#[derive(Debug, PartialEq)]
pub enum TableError {
    /// The line does not have exactly three fields.
    FieldCount { line: usize, found: usize },
    /// The age field is not a number from 0 to 255.
    BadAge { line: usize, text: String },
}

/// Exercise 17a. Prints `line <n>: expected 3 fields, found <k>` or `line <n>: bad age '<text>'`.
impl fmt::Display for TableError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!()
    }
}

/// Exercise 17b. Parses a table with one `name, age, city` row per line, fields separated by commas and trimmed.
///
/// Blank lines are skipped but still counted for the line numbers. The first error stops the parse.
/// Review of modules 4 and 5: `lines().enumerate()` gives the line numbers (from 0), and `?` returns errors early.
pub fn parse_table(text: &str) -> Result<Vec<Person>, TableError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_parsed() {
        let people = parse_table("Ada, 36, London\n\nAlan,41,Wilmslow").unwrap();
        assert_eq!(
            people,
            vec![
                Person { name: "Ada".to_string(), age: 36, city: "London".to_string() },
                Person { name: "Alan".to_string(), age: 41, city: "Wilmslow".to_string() },
            ]
        );
    }

    #[test]
    fn wrong_field_count_reports_the_line() {
        let error = parse_table("Ada,36,London\n\nGrace,85").unwrap_err();
        assert_eq!(error.to_string(), "line 3: expected 3 fields, found 2");
    }

    #[test]
    fn bad_age_reports_the_text() {
        let error = parse_table("Ada, old, London").unwrap_err();
        assert_eq!(error, TableError::BadAge { line: 1, text: "old".to_string() });
        assert_eq!(error.to_string(), "line 1: bad age 'old'");
    }

    #[test]
    fn empty_table() {
        assert_eq!(parse_table(""), Ok(vec![]));
    }
}
