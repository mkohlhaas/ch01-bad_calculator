pub fn evaluate(expression: &str) -> Result<String, String> {
    let expression = expression.trim();
    if expression.is_empty() {
        return Err("Empty expression".to_string());
    }

    // This is a very primitive implementation for demonstration.
    // It handles simple addition and subtraction of integers.
    let mut total: i64 = 0;
    let mut current_op = '+';
    let mut current_num_str = String::new();

    // Append a dummy operator to flush the last number
    let padded_expr = format!("{} ", expression);

    for c in padded_expr.chars() {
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

    Ok(total.to_string())
}
