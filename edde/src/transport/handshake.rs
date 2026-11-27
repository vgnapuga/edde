use snow::{Builder, Error, HandshakeState, Keypair};

use crate::suite::parameters::{HANDSHAKE_KEY_SIZE, HANDSHAKE_PATTERN, HANDSHAKE_PROLOGUE};

pub enum Role {
    Initiator,
    Responder,
}

struct Handshake;

impl Handshake {
    pub fn generate_keypair() -> Result<Keypair, Error> {
        Builder::new(HANDSHAKE_PATTERN.parse()?).generate_keypair()
    }

    pub fn initialize(
        role: Role,
        local_private_key: &[u8; HANDSHAKE_KEY_SIZE],
        remote_public_key: &[u8; HANDSHAKE_KEY_SIZE],
    ) -> Result<HandshakeState, Error> {
        let builder: Builder<'_> = Builder::new(HANDSHAKE_PATTERN.parse()?)
            .prologue(HANDSHAKE_PROLOGUE)?
            .local_private_key(local_private_key)?
            .remote_public_key(remote_public_key)?;

        match role {
            Role::Initiator => builder.build_initiator(),
            Role::Responder => builder.build_responder(),
        }
    }
}
