use regex::Regex;

pub fn extract_ips(input: &str) -> Vec<String> {
    let re = Regex::new(r"\b(?:\d{1,3}\.){3}\d{1,3}\b").unwrap();
    re.find_iter(input).map(|m| m.as_str().to_string()).collect()
}

pub fn extract_urls(input: &str) -> Vec<String> {
    let re = Regex::new(r"https?://[^\s/$.?#].[^\s]*").unwrap();
    re.find_iter(input).map(|m| m.as_str().to_string()).collect()
}

pub fn extract_emails(input: &str) -> Vec<String> {
    let re = Regex::new(r"[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}").unwrap();
    re.find_iter(input).map(|m| m.as_str().to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_ips() {
        let text = "Server at 192.168.1.1 and 10.0.0.1";
        assert_eq!(extract_ips(text), vec!["192.168.1.1", "10.0.0.1"]);
    }

    #[test]
    fn test_extract_emails() {
        let text = "Contact user@example.com or admin@test.org";
        assert_eq!(extract_emails(text), vec!["user@example.com", "admin@test.org"]);
    }

    #[test]
    fn test_extract_urls() {
        let text = "Visit https://example.com or http://test.org";
        assert_eq!(extract_urls(text), vec!["https://example.com", "http://test.org"]);
    }
}
