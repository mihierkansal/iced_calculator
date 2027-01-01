#[derive(Debug, Clone, Copy)]
pub enum Message {
    Equal,
    Operator(char),
    Number(char),
    Clear,
    Decimal,
    Pi,
    Sign,
}
