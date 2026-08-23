pub fn evaluate(expression: &str) -> Result<String, String> {
    let expression = expression.trim();
    if expression.is_empty() {
        return Err("Empty expression".to_string());
    }

    // This is a primitive implementation for demonstration.
    // It handles simple addition and subtraction of integers.
    let mut total: i64 = 0;
    let mut current_op = '+';
    let mut current_num_str = String::new();

    // Check if the last non-whitespace character is an operator
    if let Some(last_char) = expression.chars().rev().find(|c| !c.is_whitespace()) {
        if last_char == '+' || last_char == '-' {
            return Err("Expression ends with an operator".to_string());
        }
    }

    for c in expression.chars() {
        if c.is_ascii_digit() {
            current_num_str.push(c);
        } else if c == '+' || c == '-' {
            if !current_num_str.is_empty() {
                let num: i64 = current_num_str.parse().map_err(|_| "Invalid number")?;
                match current_op {
                    '+' => total += num,
                    '-' => total -= num,
                    _ => return Err("Unknown operator".to_string()),
                }
                current_num_str.clear();
            }
            current_op = c;
        } else if !c.is_whitespace() {
            return Err(format!("Unexpected character: {}", c));
        }
    }

    // Flush the last number if one exists
    if !current_num_str.is_empty() {
        let num: i64 = current_num_str.parse().map_err(|_| "Invalid number")?;
        match current_op {
            '+' => total += num,
            '-' => total -= num,
            _ => return Err("Unknown operator".to_string()),
        }
    }

    Ok(total.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_addition() {
        assert_eq!(evaluate("10 + 5").unwrap(), "15");
        assert_eq!(evaluate("1+2+3").unwrap(), "6");
    }

    #[test]
    fn test_subtraction() {
        assert_eq!(evaluate("10 - 5").unwrap(), "5");
        assert_eq!(evaluate("10 - 5 - 2").unwrap(), "3");
    }

    #[test]
    fn test_mixed() {
        assert_eq!(evaluate("10 + 5 - 3").unwrap(), "12");
    }

    #[test]
    fn test_whitespace() {
        assert_eq!(evaluate("  10+5  ").unwrap(), "15");
    }

    #[test]
    fn test_empty_expression() {
        assert!(evaluate("").is_err());
        assert!(evaluate("   ").is_err());
    }

    #[test]
    fn test_invalid_character() {
        assert!(evaluate("10 + a").is_err());
    }

    #[test]
    fn test_ends_with_operator() {
        assert!(evaluate("10 +").is_err());
        assert!(evaluate("10 -").is_err());
        assert!(evaluate("10 + ").is_err());
    }
}
