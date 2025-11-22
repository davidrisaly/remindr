#[allow(unused)]
pub fn calculate(top: i32, bottom: i32) -> i32 {
    (bottom..top).filter(|i| i % 2 == 1).sum();
}
