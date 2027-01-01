use rust_decimal::Decimal;
use rust_decimal::MathematicalOps;
use std::str::FromStr;

pub struct CalculatorState {
    pub current_string: String,
    pub previous_decimal: Option<Decimal>,
    pub operator: Option<char>,
    pending_operand: bool,
}

impl Default for CalculatorState {
    fn default() -> Self {
        Self {
            operator: None,
            previous_decimal: None,
            current_string: String::from("0"),
            pending_operand: false,
        }
    }
}

impl CalculatorState {
    pub fn push_digit(&mut self, digit: char) {
        self.pending_operand = false;
        if self.current_string == "0" {
            self.current_string = String::from(digit);
        } else {
            self.current_string.push(digit);
        }
    }

    pub fn pi(&mut self) {
        self.current_string = decimal_to_string(Decimal::PI);
        self.pending_operand = false;
    }

    pub fn set_operator(&mut self, operator: char) {
        if !self.pending_operand {
            if self.previous_decimal.is_some() && !self.current_string.is_empty() {
                self.calculate();
            }
            self.previous_decimal = Some(self.parse_current());
        }
        self.current_string = String::from("0");

        self.operator = Some(operator);
        self.pending_operand = true;
    }

    pub fn parse_current(&self) -> Decimal {
        Decimal::from_str(&self.current_string).unwrap_or(Decimal::ZERO)
    }

    pub fn toggle_decimal(&mut self) {
        self.pending_operand = false;
        if self.current_string.ends_with(".") {
            self.current_string = self.current_string.replace(".", "");
        } else if !self.current_string.contains(".") {
            self.current_string = format!("{}.", self.current_string);
        }
        // No useful behavior for "." if "5.4" was already typed
    }

    pub fn toggle_sign(&mut self) {
        if self.current_string == "0" {
            return;
        };
        if self.current_string.starts_with("-") {
            self.current_string = self.current_string.replace("-", "");
        } else {
            self.current_string = format!("-{}", self.current_string);
        }
    }

    pub fn calculate(&mut self) {
        if self.pending_operand {
            return;
        };
        let Some(previous) = self.previous_decimal else {
            return;
        };

        let Some(operator) = self.operator else {
            return;
        };
        let current = self.parse_current();
        let mut new_current = Decimal::ZERO;
        match operator {
            '+' => {
                new_current = previous + current;
            }
            '-' => {
                new_current = previous - current;
            }
            '/' => {
                if current == Decimal::ZERO {
                    return;
                };
                new_current = previous / current;
            }
            '*' => {
                new_current = previous * current;
            }
            '^' => {
                new_current = previous.checked_powd(current).unwrap_or(current);
            }
            _ => {}
        }
        self.current_string = decimal_to_string(new_current);
        self.previous_decimal = None;
        self.operator = None;
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

fn decimal_to_string(decimal: Decimal) -> String {
    decimal
        .round_dp_with_strategy(9, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
        .normalize()
        .to_string()
}
