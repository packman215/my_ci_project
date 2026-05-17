// Функция 1: сложение
fn add(a: i32, b: i32) -> i32 {
    a + b
}

// Функция 2: проверка на чётность
fn is_even(n: i32) -> bool {
    n % 2 == 0
}

// Функция 3: длина строки
fn string_length(s: &str) -> usize {
    s.len()
}

fn main() {
    println!("Сумма: {}", add(5, 3));
    println!("Чётное? {}", is_even(4));
    println!("Длина: {}", string_length("Привет"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_is_even() {
        assert!(is_even(10));
        assert!(!is_even(7));
        assert!(is_even(0));
    }

    #[test]
    fn test_string_length() {
        assert_eq!(string_length("rust"), 4);
        assert_eq!(string_length(""), 0);
    }
}
