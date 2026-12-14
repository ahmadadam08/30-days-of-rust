/// Takes ownership of `text`, computes its byte length, and returns both back.
pub fn take_and_return_length(_text: String) -> (String, usize) {
    todo!("Day 03: implement take_and_return_length")
}

/// Takes ownership of `base`, appends `suffix`, and returns the updated `String`.
pub fn append_suffix(_base: String, _suffix: &str) -> String {
    todo!("Day 03: implement append_suffix")
}

/// Clones `original` and produces `(cloned_original, uppercased_clone)`.
pub fn clone_and_uppercase(_original: &str) -> (String, String) {
    todo!("Day 03: implement clone_and_uppercase")
}

/// Splits `sentence` at the first ASCII space into `(first_word, rest_trimmed)`.
///
/// If there is no space, returns `(sentence.trim().to_string(), String::new())`.
pub fn split_first_word_owned(_sentence: String) -> (String, String) {
    todo!("Day 03: implement split_first_word_owned")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_03_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-03");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 03"]
    fn test_take_and_return_length() {
        let s = String::from("rustacean");
        let (returned, len) = take_and_return_length(s);
        assert_eq!(returned, "rustacean");
        assert_eq!(len, 9);
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 03"]
    fn test_append_suffix() {
        let out = append_suffix(String::from("hello"), "-rust");
        assert_eq!(out, "hello-rust");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 03"]
    fn test_clone_and_uppercase() {
        let (orig, upper) = clone_and_uppercase("Ahmad");
        assert_eq!(orig, "Ahmad");
        assert_eq!(upper, "AHMAD");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 03"]
    fn test_split_first_word_owned() {
        assert_eq!(
            split_first_word_owned(String::from("cargo build --release")),
            (String::from("cargo"), String::from("build --release"))
        );
        assert_eq!(
            split_first_word_owned(String::from("single")),
            (String::from("single"), String::new())
        );
    }
}
