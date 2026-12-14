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
/// A line is checked for its number of fields before its age.
pub fn parse_table(text: &str) -> Result<Vec<Person>, TableError> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn rows_are_parsed() {
        let people = parse_table("Ada, 36, London\n\nAlan,41,Wilmslow").unwrap();
        assert_eq!(
            people,
            vec![
                Person {
                    name: "Ada".to_string(),
                    age: 36,
                    city: "London".to_string()
                },
                Person {
                    name: "Alan".to_string(),
                    age: 41,
                    city: "Wilmslow".to_string()
                },
            ]
        );
    }

    #[test_guard::test]
    fn wrong_field_count_reports_the_line() {
        let error = parse_table("Ada,36,London\n\nGrace,85").unwrap_err();
        assert_eq!(error.to_string(), "line 3: expected 3 fields, found 2");
    }

    #[test_guard::test]
    fn bad_age_reports_the_text() {
        let error = parse_table("Ada, old, London").unwrap_err();
        assert_eq!(
            error,
            TableError::BadAge {
                line: 1,
                text: "old".to_string()
            }
        );
        assert_eq!(error.to_string(), "line 1: bad age 'old'");
    }

    #[test_guard::test]
    fn empty_table() {
        assert_eq!(parse_table(""), Ok(vec![]));
    }

    fn person(name: &str, age: u8, city: &str) -> Person {
        Person {
            name: name.to_string(),
            age,
            city: city.to_string(),
        }
    }

    #[test_guard::test]
    fn a_blank_table_has_no_rows() {
        assert_eq!(parse_table("  \n\n   \n"), Ok(vec![]));
    }

    #[test_guard::test]
    fn fields_are_trimmed_and_inner_spaces_are_kept() {
        assert_eq!(
            parse_table("  Ada Lovelace ,  36 ,  Saint  Petersburg  "),
            Ok(vec![person("Ada Lovelace", 36, "Saint  Petersburg")])
        );
    }

    #[test_guard::test]
    fn rows_keep_the_order_of_the_lines() {
        assert_eq!(
            parse_table("B,2,y\nA,1,x\nC,3,z\n"),
            Ok(vec![
                person("B", 2, "y"),
                person("A", 1, "x"),
                person("C", 3, "z")
            ])
        );
    }

    #[test_guard::test]
    fn the_age_range_is_zero_to_255() {
        assert_eq!(
            parse_table("a,0,x\nb,255,y"),
            Ok(vec![person("a", 0, "x"), person("b", 255, "y")])
        );
    }

    #[test_guard::test]
    fn an_age_above_255_is_bad() {
        let error = parse_table("a,256,x").unwrap_err();
        assert_eq!(
            error,
            TableError::BadAge {
                line: 1,
                text: "256".to_string()
            }
        );
    }

    #[test_guard::test]
    fn a_negative_or_fractional_age_is_bad() {
        assert_eq!(
            parse_table("a,-1,x"),
            Err(TableError::BadAge {
                line: 1,
                text: "-1".to_string()
            })
        );
        assert_eq!(
            parse_table("a,3.5,x"),
            Err(TableError::BadAge {
                line: 1,
                text: "3.5".to_string()
            })
        );
    }

    #[test_guard::test]
    fn an_empty_age_is_bad_and_reported_as_empty_text() {
        assert_eq!(
            parse_table("a,,x"),
            Err(TableError::BadAge {
                line: 1,
                text: String::new()
            })
        );
        assert_eq!(
            parse_table("a,  ,x").unwrap_err().to_string(),
            "line 1: bad age ''"
        );
    }

    #[test_guard::test]
    fn the_bad_age_text_is_trimmed() {
        assert_eq!(
            parse_table("a,  old  ,x"),
            Err(TableError::BadAge {
                line: 1,
                text: "old".to_string()
            })
        );
    }

    #[test_guard::test]
    fn too_few_fields() {
        assert_eq!(
            parse_table("Grace"),
            Err(TableError::FieldCount { line: 1, found: 1 })
        );
        assert_eq!(
            parse_table("Grace,85"),
            Err(TableError::FieldCount { line: 1, found: 2 })
        );
    }

    #[test_guard::test]
    fn too_many_fields() {
        assert_eq!(
            parse_table("a,1,b,c"),
            Err(TableError::FieldCount { line: 1, found: 4 })
        );
        assert_eq!(
            parse_table("a,1,b,"),
            Err(TableError::FieldCount { line: 1, found: 4 })
        );
    }

    #[test_guard::test]
    fn the_field_count_is_checked_before_the_age() {
        assert_eq!(
            parse_table("a,old,b,c"),
            Err(TableError::FieldCount { line: 1, found: 4 })
        );
        assert_eq!(
            parse_table("a,old"),
            Err(TableError::FieldCount { line: 1, found: 2 })
        );
    }

    #[test_guard::test]
    fn line_numbers_start_at_one_and_count_blank_lines() {
        assert_eq!(
            parse_table("\n\na,x,b"),
            Err(TableError::BadAge {
                line: 3,
                text: "x".to_string()
            })
        );
    }

    #[test_guard::test]
    fn whitespace_only_lines_are_skipped_but_counted() {
        assert_eq!(
            parse_table("a,1,x\n   \nb"),
            Err(TableError::FieldCount { line: 3, found: 1 })
        );
    }

    #[test_guard::test]
    fn the_first_error_stops_the_parse() {
        assert_eq!(
            parse_table("a,1,x\nb,old,y\nc"),
            Err(TableError::BadAge {
                line: 2,
                text: "old".to_string()
            })
        );
    }

    #[test_guard::test]
    fn a_final_newline_adds_no_row_and_no_error() {
        assert_eq!(parse_table("a,1,x\n"), Ok(vec![person("a", 1, "x")]));
    }

    #[test_guard::test]
    fn unicode_fields_are_kept() {
        assert_eq!(
            parse_table("Zoë, 30, Zürich"),
            Ok(vec![person("Zoë", 30, "Zürich")])
        );
    }

    #[test_guard::test]
    fn display_of_each_error() {
        assert_eq!(
            TableError::FieldCount { line: 12, found: 4 }.to_string(),
            "line 12: expected 3 fields, found 4"
        );
        assert_eq!(
            TableError::BadAge {
                line: 7,
                text: "x y".to_string()
            }
            .to_string(),
            "line 7: bad age 'x y'"
        );
    }
}
