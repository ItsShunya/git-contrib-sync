/// Extensions GitHub counts in a repo's language bar, one per line. Made by
/// utils/languages.sh.
const CODE: &str = include_str!("languages.txt");

/// True for a lowercase extension like "rs", false for "md", "json" or "png".
pub fn is_code(extension: &str) -> bool {
    CODE.lines().any(|line| line == extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_code_counts() {
        for code in ["rs", "py", "nix", "ts", "html"] {
            assert!(is_code(code), "{code}");
        }
        for other in ["md", "json", "yaml", "png", "pdf", "lock"] {
            assert!(!is_code(other), "{other}");
        }
    }
}
