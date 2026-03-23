pub fn fibonacci_recursivo(n: u64) -> u64 {
    if n <= 1 {
        n
    } else {
        fibonacci_recursivo(n - 1) + fibonacci_recursivo(n - 2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fibonacci_de_0() {
        assert_eq!(fibonacci_recursivo(0), 0);
    }

    #[test]
    fn fibonacci_de_1() {
        assert_eq!(fibonacci_recursivo(1), 1);
    }

    #[test]
    fn fibonacci_de_6() {
        assert_eq!(fibonacci_recursivo(6), 8);
    }
}