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

    const TEST_KEY_1: [u8; HANDSHAKE_KEY_SIZE] = [1u8; HANDSHAKE_KEY_SIZE];
    const TEST_KEY_2: [u8; HANDSHAKE_KEY_SIZE] = [2u8; HANDSHAKE_KEY_SIZE];

    mod generate {
        use super::*;
        use std::collections::HashSet;

        #[test]
        fn generate_returns_non_zero_keys() {
            let keypair = HandshakeKeypair::generate().unwrap();

            assert_ne!(keypair.private_key, [0u8; HANDSHAKE_KEY_SIZE]);
            assert_ne!(keypair.public_key, [0u8; HANDSHAKE_KEY_SIZE]);
        }

        #[test]
        fn generate_unique_keypairs() {
            let mut seen: HashSet<[u8; HANDSHAKE_KEY_SIZE]> = HashSet::new();

            for _ in 0..32 {
                let keypair = HandshakeKeypair::generate().unwrap();

                assert!(seen.insert(keypair.private_key));
                assert!(seen.insert(keypair.public_key));
            }
        }
    }

    mod zeroize {
        use super::*;

        #[test]
        fn zeroize_clears_private_key() {
            let mut keypair = HandshakeKeypair {
                private_key: TEST_KEY_1,
                public_key: TEST_KEY_2,
            };
            keypair.zeroize();

            assert_eq!(keypair.private_key, [0u8; HANDSHAKE_KEY_SIZE]);
        }

        #[test]
        fn zeroize_keeps_public_key() {
            let mut keypair = HandshakeKeypair {
                private_key: TEST_KEY_1,
                public_key: TEST_KEY_2,
            };

            keypair.zeroize();

            assert_eq!(keypair.public_key, TEST_KEY_2);
        }
    }

    mod debug {
        use super::*;

        #[test]
        fn redacts_private_key() {
            let keypair = HandshakeKeypair {
                private_key: TEST_KEY_1,
                public_key: TEST_KEY_2,
            };

            let output = format!("{keypair:?}");
            let private_debug = format!("{:?}", keypair.private_key);

            assert!(!output.contains(&private_debug));
        }

        #[test]
        fn redacts_public_key() {
            let keypair = HandshakeKeypair {
                private_key: TEST_KEY_1,
                public_key: TEST_KEY_2,
            };

            let output = format!("{keypair:?}");
            let public_debug = format!("{:?}", keypair.public_key);

            assert!(!output.contains(&public_debug));
        }
    }
}
