pub fn format_operator(op: &char) -> String {
    match op {
        '+' => "+".to_string(),
        '-' => "-".to_string(),
        '/' => "÷".to_string(),
        '*' => "×".to_string(),
        '^' => "^".to_string(),

        _ => op.to_string(),
    }
}
