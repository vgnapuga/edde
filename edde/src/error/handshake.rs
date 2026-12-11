use std::fmt;

pub type HandshakeResult<T> = std::result::Result<T, HandshakeError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnAction {
    Write,
    Read,
}

#[derive(Debug)]
pub enum HandshakeError {
    Noise(snow::Error),
    NotFinished,
    NotOurTurn(TurnAction),
}

impl fmt::Display for HandshakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Noise(error) => write!(f, "handshake noise error: {error}"),
            Self::NotOurTurn(TurnAction::Write) => {
                f.write_str("not this side's turn to write handshake message")
            }
            Self::NotOurTurn(TurnAction::Read) => {
                f.write_str("not this side's turn to read handshake message")
            }
            Self::NotFinished => f.write_str("handshake is not finished"),
        }
    }
}

impl std::error::Error for HandshakeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Noise(error) => Some(error),
            _ => None,
        }
    }
}

impl From<snow::Error> for HandshakeError {
    fn from(err: snow::Error) -> Self {
        Self::Noise(err)
    }
}
