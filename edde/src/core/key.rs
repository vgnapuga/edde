use crate::{
    error::{KeyError, KeyResult},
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
    pub fn generate() -> KeyResult<Self> {
        let keypair = Builder::new(HANDSHAKE_PATTERN.parse()?).generate_keypair()?;

        let private_key_unchecked = Zeroizing::new(keypair.private);

        let public_key: [u8; HANDSHAKE_KEY_SIZE] = keypair
            .public
            .as_slice()
            .try_into()
            .map_err(|_| KeyError::InvalidKey)?;

        let private_key = private_key_unchecked
            .as_slice()
            .try_into()
            .map_err(|_| KeyError::InvalidKey)?;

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

    mod generate_tests {
        use super::*;

        #[test]
        fn generate_valid_public_key() {
            let keypair = HandshakeKeypair::generate().unwrap();

            assert_ne!(keypair.public_key, [0u8; HANDSHAKE_KEY_SIZE]);
        }

        #[test]
        fn generate_valid_private_key() {
            let keypair = HandshakeKeypair::generate().unwrap();

            assert_ne!(keypair.private_key, [0u8; HANDSHAKE_KEY_SIZE]);
        }

        #[test]
        fn generate_different_keys() {
            let keypair = HandshakeKeypair::generate().unwrap();

            assert_ne!(keypair.public_key, keypair.private_key)
        }

        #[test]
        fn generate_different_keypairs() {
            let keypair_1 = HandshakeKeypair::generate().unwrap();
            let keypair_2 = HandshakeKeypair::generate().unwrap();

            assert_ne!(keypair_1.private_key, keypair_2.private_key);
            assert_ne!(keypair_1.public_key, keypair_2.public_key);
        }
    }

    mod zeroize_tests {
        use super::*;

        const TEST_PRIVATE_KEY: [u8; HANDSHAKE_KEY_SIZE] = [1u8; HANDSHAKE_KEY_SIZE];
        const TEST_PUBLIC_KEY: [u8; HANDSHAKE_KEY_SIZE] = [2u8; HANDSHAKE_KEY_SIZE];

        #[test]
        fn zeroize_clears_private_key() {
            let mut keypair = HandshakeKeypair {
                private_key: TEST_PRIVATE_KEY,
                public_key: TEST_PUBLIC_KEY,
            };
            keypair.zeroize();

            assert_eq!(keypair.private_key, [0u8; HANDSHAKE_KEY_SIZE]);
        }

        #[test]
        fn zeroize_keeps_public_key() {
            let mut keypair = HandshakeKeypair {
                private_key: TEST_PRIVATE_KEY,
                public_key: TEST_PUBLIC_KEY,
            };

            keypair.zeroize();

            assert_eq!(keypair.public_key, TEST_PUBLIC_KEY);
        }
    }

    #[test]
    fn debug_redact_keys() {
        let keypair_1 = HandshakeKeypair::generate().unwrap();
        let keypair_2 = HandshakeKeypair {
            public_key: keypair_1.private_key,
            private_key: keypair_1.public_key,
        };

        assert_eq!(format!("{keypair_1:?}"), format!("{keypair_2:?}"))
    }
}
