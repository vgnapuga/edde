use crate::{
    error::{Error, Result},
    suite::parameters::{HANDSHAKE_KEY_SIZE, HANDSHAKE_PATTERN},
};
use snow::Builder;
use std::fmt::{self, Debug};

pub struct HandshakeKeypair {
    private_key: [u8; HANDSHAKE_KEY_SIZE],
    public_key: [u8; HANDSHAKE_KEY_SIZE],
}

impl HandshakeKeypair {
    pub fn generate() -> Result<Self> {
        let keypair = Builder::new(HANDSHAKE_PATTERN.parse()?).generate_keypair()?;

        Ok(Self {
            private_key: keypair.private.try_into().map_err(|_| Error::InvalidKey)?,
            public_key: keypair.public.try_into().map_err(|_| Error::InvalidKey)?,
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
            .field("public_key", &self.public_key)
            .field("private_key", &"<private_key>")
            .finish()
    }
}
