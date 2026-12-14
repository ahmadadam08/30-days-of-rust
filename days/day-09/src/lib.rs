use std::fmt;

/// Custom error type for configuration parsing and validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigError {
    MissingDelimiter(String),
    EmptyKey,
    InvalidPort(String),
    MissingField(&'static str),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, _f: &mut fmt::Formatter<'_>) -> fmt::Result {
        todo!("Day 09: implement Display for ConfigError")
    }
}

impl std::error::Error for ConfigError {}

/// Parsed application configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
}

/// Validates that `raw` parses as a non-zero `u16` port number.
pub fn validate_port(_raw: &str) -> Result<u16, ConfigError> {
    todo!("Day 09: implement validate_port")
}

/// Parses a single `KEY=VALUE` configuration line.
pub fn parse_config_line(_line: &str) -> Result<(String, String), ConfigError> {
    todo!("Day 09: implement parse_config_line")
}

/// Parses multi-line config text into `AppConfig` (requires `HOST` and `PORT`).
pub fn parse_config(_raw: &str) -> Result<AppConfig, ConfigError> {
    todo!("Day 09: implement parse_config using ?")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smoke_day_09_ready() {
        assert_eq!(env!("CARGO_PKG_NAME"), "day-09");
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 09"]
    fn test_validate_port() {
        assert_eq!(validate_port("8080"), Ok(8080));
        assert!(matches!(
            validate_port("0"),
            Err(ConfigError::InvalidPort(_))
        ));
        assert!(matches!(
            validate_port("abc"),
            Err(ConfigError::InvalidPort(_))
        ));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 09"]
    fn test_parse_config_line() {
        assert_eq!(
            parse_config_line("HOST = 127.0.0.1 "),
            Ok((String::from("HOST"), String::from("127.0.0.1")))
        );
        assert!(matches!(
            parse_config_line("INVALID_LINE"),
            Err(ConfigError::MissingDelimiter(_))
        ));
        assert!(matches!(
            parse_config_line("=val"),
            Err(ConfigError::EmptyKey)
        ));
    }

    #[test]
    #[ignore = "Hapus #[ignore] setelah menyelesaikan latihan Day 09"]
    fn test_parse_config() {
        let cfg = parse_config(
            "# comment
HOST=0.0.0.0
PORT=3000
",
        )
        .expect("valid config");
        assert_eq!(
            cfg,
            AppConfig {
                host: String::from("0.0.0.0"),
                port: 3000
            }
        );
        assert!(matches!(
            parse_config(
                "HOST=localhost
"
            ),
            Err(ConfigError::MissingField("PORT"))
        ));
    }
}
