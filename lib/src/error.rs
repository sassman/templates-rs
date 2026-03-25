use std::fmt;

/// Categorizes the kind of error that occurred.
///
/// This enum is `#[non_exhaustive]` so new variants can be added
/// in future versions without breaking downstream code.
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// An operation received an invalid argument.
    InvalidArgument,
    /// A requested resource was not found.
    NotFound,
    /// Any other error not covered by the variants above.
    Other,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument => write!(f, "invalid argument"),
            Self::NotFound => write!(f, "not found"),
            Self::Other => write!(f, "other error"),
        }
    }
}

/// The error type for this crate.
///
/// Wraps an [`ErrorKind`] and an optional boxed source error.
/// Inner error types are never exposed in the public API —
/// this avoids leaking transitive dependencies to consumers.
///
/// Modeled after `std::io::Error`. See
/// <https://d34dl0ck.me/rust-bites-designing-error-types-in-rust-libraries/index.html>
/// for the rationale behind this design.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl Error {
    /// Creates a new `Error` from an [`ErrorKind`].
    pub fn new(kind: ErrorKind) -> Self {
        Self {
            kind,
            source: None,
        }
    }

    /// Creates a new `Error` with a source error.
    ///
    /// The source is boxed and its concrete type is hidden from
    /// consumers, preventing transitive dependency leakage.
    pub fn with_source(
        kind: ErrorKind,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            kind,
            source: Some(Box::new(source)),
        }
    }

    /// Returns the [`ErrorKind`] of this error.
    pub fn kind(&self) -> &ErrorKind {
        &self.kind
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind)
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_ref()
            .map(|e| e.as_ref() as &(dyn std::error::Error + 'static))
    }
}
