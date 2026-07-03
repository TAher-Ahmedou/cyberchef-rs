pub fn text_stats(input: &str) -> String {
    let chars = input.chars().count();
    let words = input.split_whitespace().count();
    let lines = input.lines().count();
    let bytes = input.len();
    format!(
        "Characters : {}\nWords      : {}\nLines      : {}\nBytes      : {}",
        chars, words, lines, bytes
    )
}

pub fn entropy(input: &str) -> f64 {
    if input.is_empty() { return 0.0; }
    let len = input.len() as f64;
    let mut freq = [0u32; 256];
    for b in input.bytes() { freq[b as usize] += 1; }
    freq.iter()
        .filter(|&&c| c > 0)
        .map(|&c| { let p = c as f64 / len; -p * p.log2() })
        .sum()
}

pub fn reverse_text(input: &str) -> String {
    input.chars().rev().collect()
}

pub fn count_char(input: &str, ch: char) -> usize {
    input.chars().filter(|&c| c == ch).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_stats() {
        let result = text_stats("hello world");
        assert!(result.contains("Words      : 2"));
    }

    #[test]
    fn test_entropy_empty() {
        assert_eq!(entropy(""), 0.0);
    }

    #[test]
    fn test_reverse() {
        assert_eq!(reverse_text("hello"), "olleh");
    }

    #[test]
    fn test_count_char() {
        assert_eq!(count_char("hello", 'l'), 2);
    }
}
