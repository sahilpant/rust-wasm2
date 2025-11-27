#[unsafe(no_mangle)]
pub extern "C" fn evaluate(amount: i32, risk_score:i32) -> i32 {
    if amount > 10_000 && risk_score < 50 {
        0
    } else {
        1
    }
}
