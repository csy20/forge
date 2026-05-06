pub fn hello() -> String {
    "Hello, world!".to_string()
}

pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hello() {
        let result = hello();
        assert_eq!(result, "Hello, world!");
    }

    #[test]
    fn test_add() {
        let result = add(2, 3);
        assert_eq!(result, 5);
    }

    #[test]
    fn test_add_negative() {
        let result = add(-1, 1);
        assert_eq!(result, 0);
    }
}
