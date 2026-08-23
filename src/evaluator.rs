#[derive(Debug, Clone, PartialEq)]
enum Token {
    Number(f64),
    Op(char),
    LParen,
    RParen,
}

fn get_precedence(op: char) -> i32 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        _ => 0,
    }
}

fn tokenize(expression: &str) -> Result<Vec<Token>, String> {
    let mut tokens = Vec::new();
    let mut chars = expression.chars().peekable();

    while let Some(&c) = chars.peek() {
        match c {
            ' ' | '\t' | '\r' | '\n' => {
                chars.next();
            }
            '0'..='9' | '.' => {
                let mut num_str = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == '.' {
                        num_str.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                let num = num_str.parse::<f64>().map_err(|_| format!("Invalid number: {}", num_str))?;
                tokens.push(Token::Number(num));
            }
            '+' | '-' | '*' | '/' => {
                tokens.push(Token::Op(c));
                chars.next();
            }
            '(' => {
                tokens.push(Token::LParen);
                chars.next();
            }
            ')' => {
                tokens.push(Token::RParen);
                chars.next();
            }
            _ => return Err(format!("Unexpected character: {}", c)),
        }
    }
    Ok(tokens)
}

fn shunting_yard(tokens: Vec<Token>) -> Result<Vec<Token>, String> {
    let mut output_queue = Vec::new();
    let mut operator_stack = Vec::new();

    for token in tokens {
        match token {
            Token::Number(_) => output_queue.push(token),
            Token::Op(op) => {
                while let Some(Token::Op(top_op)) = operator_stack.last() {
                    if get_precedence(*top_op) >= get_precedence(op) {
                        output_queue.push(operator_stack.pop().unwrap());
                    } else {
                        break;
                    }
                }
                operator_stack.push(Token::Op(op));
            }
            Token::LParen => operator_stack.push(Token::LParen),
            Token::RParen => {
                let mut found_lparen = false;
                while let Some(top) = operator_stack.pop() {
                    if top == Token::LParen {
                        found_lparen = true;
                        break;
                    }
                    output_queue.push(top);
                }
                if !found_lparen {
                    return Err("Mismatched parentheses".to_string());
                }
            }
        }
    }

    while let Some(op) = operator_stack.pop() {
        if op == Token::LParen {
            return Err("Mismatched parentheses".to_string());
        }
        output_queue.push(op);
    }

    Ok(output_queue)
}

fn evaluate_rpn(postfix: Vec<Token>) -> Result<f64, String> {
    let mut stack = Vec::new();

    for token in postfix {
        match token {
            Token::Number(n) => stack.push(n),
            Token::Op(op) => {
                let b = stack.pop().ok_or("Invalid expression")?;
                let a = stack.pop().ok_or("Invalid expression")?;
                let res = match op {
                    '+' => a + b,
                    '-' => a - b,
                    '*' => a * b,
                    '/' => {
                        if b == 0.0 {
                            return Err("Division by zero".to_string());
                        }
                        a / b
                    }
                    _ => return Err(format!("Unknown operator: {}", op)),
                };
                stack.push(res);
            }
            _ => return Err("Unexpected token in RPN".to_string()),
        }
    }

    if stack.len() == 1 {
        Ok(stack[0])
    } else {
        Err("Invalid expression".to_string())
    }
}

pub fn evaluate(expression: &str) -> Result<String, String> {
    let tokens = tokenize(expression)?;
    let postfix = shunting_yard(tokens)?;
    let result = evaluate_rpn(postfix)?;
    Ok(result.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize() {
        // Test numbers and operators
        let tokens = tokenize("10 + 5.5 * 2").unwrap();
        assert_eq!(tokens, vec![
            Token::Number(10.0),
            Token::Op('+'),
            Token::Number(5.5),
            Token::Op('*'),
            Token::Number(2.0),
        ]);

        // Test parentheses and whitespace
        let tokens = tokenize(" ( 1 + 2 ) ").unwrap();
        assert_eq!(tokens, vec![
            Token::LParen,
            Token::Number(1.0),
            Token::Op('+'),
            Token::Number(2.0),
            Token::RParen,
        ]);

        // Test division and subtraction
        let tokens = tokenize("10 / 2 - 1").unwrap();
        assert_eq!(tokens, vec![
            Token::Number(10.0),
            Token::Op('/'),
            Token::Number(2.0),
            Token::Op('-'),
            Token::Number(1.0),
        ]);

        // Test error on invalid character
        assert!(tokenize("10 + a").is_err());
    }

    #[test]
    fn test_basic_arithmetic() {
        assert_eq!(evaluate("10 + 5").unwrap(), "15");
        assert_eq!(evaluate("10 - 5").unwrap(), "5");
        assert_eq!(evaluate("10 * 5").unwrap(), "50");
        assert_eq!(evaluate("10 / 5").unwrap(), "2");
    }

    #[test]
    fn test_precedence() {
        assert_eq!(evaluate("3 + 4 * 2").unwrap(), "11");
        assert_eq!(evaluate("10 - 2 * 3").unwrap(), "4");
        assert_eq!(evaluate("10 / 2 + 3").unwrap(), "8");
    }

    #[test]
    fn test_parentheses() {
        assert_eq!(evaluate("(3 + 4) * 2").unwrap(), "14");
        assert_eq!(evaluate("10 / (2 + 3)").unwrap(), "2");
        assert_eq!(evaluate("((1 + 2) * 3) - 4").unwrap(), "5");
    }

    #[test]
    fn test_floats() {
        // Using a small epsilon for float comparison if needed, 
        // but for these simple ones to_string should match.
        assert_eq!(evaluate("5 / 2").unwrap(), "2.5");
        assert_eq!(evaluate("1.5 + 2.5").unwrap(), "4");
    }

    #[test]
    fn test_errors() {
        assert!(evaluate("10 / 0").is_err());
        assert!(evaluate("10 + (5 * 2").is_err());
        assert!(evaluate("10 + 5)").is_err());
        assert!(evaluate("").is_err());
        assert!(evaluate("abc").is_err());
    }
}
