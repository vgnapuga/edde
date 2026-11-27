use snow::{Builder, Error, Keypair};

use crate::suite::parameters::HANDSHAKE_PATTERN;

pub fn generate_handshake_keypair() -> Result<Keypair, Error> {
    Builder::new(HANDSHAKE_PATTERN.parse()?).generate_keypair()
}
