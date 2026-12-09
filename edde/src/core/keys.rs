use crate::{
    error::{Error, Result},
    suite::parameters::{HANDSHAKE_KEY_SIZE, HANDSHAKE_PATTERN},
};
use snow::Builder;
use std::fmt::{self, Debug};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

#[derive(Zeroize, ZeroizeOnDrop)]
pub struct HandshakeKeypair {
    private_key: [u8; HANDSHAKE_KEY_SIZE],
    #[zeroize(skip)]
    public_key: [u8; HANDSHAKE_KEY_SIZE],
}

impl HandshakeKeypair {
    pub fn generate() -> Result<Self> {
        let keypair = Builder::new(HANDSHAKE_PATTERN.parse()?).generate_keypair()?;

        let private_key: [u8; HANDSHAKE_KEY_SIZE] = Zeroizing::new(keypair.private)
            .as_slice()
            .try_into()
            .map_err(|_| Error::InvalidKey)?;
        let public_key: [u8; HANDSHAKE_KEY_SIZE] = keypair
            .public
            .as_slice()
            .try_into()
            .map_err(|_| Error::InvalidKey)?;

        Ok(Self {
            private_key,
            public_key,
        })
    }

    pub fn private_key(&self) -> &[u8; HANDSHAKE_KEY_SIZE] {
        &self.private_key
    }

    pub fn public_key(&self) -> &[u8; HANDSHAKE_KEY_SIZE] {
        &self.public_key
    }
}

impl Debug for HandshakeKeypair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HandshakeKeypair")
            .field("public_key", &"<redacted>")
            .field("private_key", &"<redacted>")
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zeroize::Zeroize;

    #[test]
    fn zeroize_clears_private_key() {
        let mut keypair = HandshakeKeypair::generate().unwrap();

        keypair.zeroize();

        assert_eq!(keypair.private_key, [0u8; HANDSHAKE_KEY_SIZE]);
    }

    #[test]
    fn zeroize_keeps_public_key() {
        let mut keypair = HandshakeKeypair::generate().unwrap();
        let public_key = keypair.public_key;

        keypair.zeroize();

        assert_eq!(public_key, keypair.public_key);
    }
}
