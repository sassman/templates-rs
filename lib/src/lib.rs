//! # {{project-name}}
//!
//! {{description}}

pub mod error;
pub mod types;

pub use error::{Error, ErrorKind};

/// Example function demonstrating the error type.
///
/// Replace this with your actual library API.
pub fn greet(name: &str) -> Result<String, Error> {
    if name.is_empty() {
        return Err(Error::new(ErrorKind::InvalidArgument));
    }
    Ok(format!("Hello, {name}!"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_with_name() {
        let result = greet("world").unwrap();
        assert_eq!(result, "Hello, world!");
    }

    #[test]
    fn greet_empty_name_errors() {
        let err = greet("").unwrap_err();
        assert_eq!(err.kind(), &ErrorKind::InvalidArgument);
    }
}
