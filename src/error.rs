use std::fmt;
#[derive(Debug)]
pub enum ZapError {
    HTTPError(reqwest::Error),
    InvalidHeader(String),
    InvalidMethod(String),
}

impl fmt::Display for ZapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ZapError::HTTPError(err) => write!(f, "HTTP error: {}", err),
            ZapError::InvalidHeader(header) => {
                write!(f, "Invalid header format (expected Key: Value): {}", header)
            }
            ZapError::InvalidMethod(method) => write!(f, "Invalid HTTP method: {}", method),
        }
    }
}

impl From<reqwest::Error> for ZapError {
    fn from(err: reqwest::Error) -> Self {
        ZapError::HTTPError(err)
    }
}
