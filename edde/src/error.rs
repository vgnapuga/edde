use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Noise(snow::Error),
    InvalidKey,
    NotOurTurn,
    HandshakeNotFinished,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Noise(error) => write!(f, "noise error: {error}"),
            Self::InvalidKey => f.write_str("invalid key length"),
            Self::NotOurTurn => f.write_str("not this side's turn"),
            Self::HandshakeNotFinished => f.write_str("handshake is not finished"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Noise(error) => Some(error),
            _ => None,
        }
    }
}

impl From<snow::Error> for Error {
    fn from(value: snow::Error) -> Self {
        Self::Noise(value)
    }
}
