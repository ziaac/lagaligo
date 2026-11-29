//! Minimal CSV reader for the embedded data files. RFC 4180 subset: quoted fields, doubled quotes,
//! LF or CRLF line ends. No I/O: it parses a string that the caller already has.

#[derive(Debug, PartialEq, Eq)]
pub enum CsvError {
    /// A quoted field was opened and never closed. `line` is where the file ended.
    UnterminatedQuote { line: usize },
}

impl std::fmt::Display for CsvError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CsvError::UnterminatedQuote { line } => write!(f, "unterminated quoted field (file ends at line {line})"),
        }
    }
}

impl std::error::Error for CsvError {}

pub fn parse(text: &str) -> Result<Vec<Vec<String>>, CsvError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut line = 1usize;
    let mut chars = text.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            match c {
                '"' => {
                    if chars.peek() == Some(&'"') {
                        chars.next();
                        field.push('"');
                    } else {
                        in_quotes = false;
                    }
                }
                '\n' => {
                    line += 1;
                    field.push('\n');
                }
                _ => field.push(c),
            }
        } else {
            match c {
                '"' if field.is_empty() => in_quotes = true,
                ',' => row.push(std::mem::take(&mut field)),
                '\r' => {}
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                    line += 1;
                }
                _ => field.push(c),
            }
        }
    }
    if in_quotes {
        return Err(CsvError::UnterminatedQuote { line });
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_rows_and_crlf() {
        let rows = parse("a,b\r\n1,2\r\n").unwrap();
        assert_eq!(rows, vec![vec!["a", "b"], vec!["1", "2"]]);
    }

    #[test]
    fn quoted_fields_keep_commas_and_doubled_quotes() {
        let rows = parse("x,\"a, b\",\"say \"\"hi\"\"\"\n").unwrap();
        assert_eq!(rows, vec![vec!["x", "a, b", "say \"hi\""]]);
    }

    #[test]
    fn empty_fields_are_kept() {
        let rows = parse("a,,c\n,,\n").unwrap();
        assert_eq!(rows, vec![vec!["a", "", "c"], vec!["", "", ""]]);
    }

    #[test]
    fn last_row_without_newline() {
        assert_eq!(parse("a,b").unwrap(), vec![vec!["a", "b"]]);
    }

    #[test]
    fn unterminated_quote_is_an_error_not_a_guess() {
        assert!(matches!(parse("a,\"b\n"), Err(CsvError::UnterminatedQuote { .. })));
    }

    #[test]
    fn byte_order_mark_is_ignored() {
        assert_eq!(parse("\u{feff}k,v\n").unwrap(), vec![vec!["k", "v"]]);
    }
}
