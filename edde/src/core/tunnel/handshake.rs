use snow::{Builder, HandshakeState};

use crate::{
    error::{HandshakeError, HandshakeResult, TurnAction},
    suite::parameters::{HANDSHAKE_KEY_SIZE, HANDSHAKE_PATTERN, HANDSHAKE_PROLOGUE},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandshakeRole {
    Initiator,
    Responder,
}

pub struct Handshake {
    state: HandshakeState,
}

impl Handshake {
    pub fn build(
        role: HandshakeRole,
        local_private_key: &[u8; HANDSHAKE_KEY_SIZE],
        remote_public_key: &[u8; HANDSHAKE_KEY_SIZE],
    ) -> HandshakeResult<Self> {
        let builder = Builder::new(HANDSHAKE_PATTERN.parse()?)
            .prologue(HANDSHAKE_PROLOGUE)?
            .local_private_key(local_private_key)?
            .remote_public_key(remote_public_key)?;

        let state = match role {
            HandshakeRole::Initiator => builder.build_initiator()?,
            HandshakeRole::Responder => builder.build_responder()?,
        };

        Ok(Self { state })
    }

    pub fn is_my_turn(&self) -> bool {
        self.state.is_my_turn()
    }

    pub fn is_finished(&self) -> bool {
        self.state.is_handshake_finished()
    }

    pub fn write_message(&mut self, payload: &[u8], out: &mut [u8]) -> HandshakeResult<usize> {
        if !self.state.is_my_turn() {
            return Err(HandshakeError::NotOurTurn(TurnAction::Write));
        }

        Ok(self.state.write_message(payload, out)?)
    }

    pub fn read_message(&mut self, message: &[u8], payload: &mut [u8]) -> HandshakeResult<usize> {
        if self.state.is_my_turn() {
            return Err(HandshakeError::NotOurTurn(TurnAction::Read));
        }

        Ok(self.state.read_message(message, payload)?)
    }

    pub(crate) fn into_transport_state(self) -> HandshakeResult<snow::TransportState> {
        if !self.state.is_handshake_finished() {
            return Err(HandshakeError::NotFinished);
        }

        Ok(self.state.into_transport_mode()?)
    }
}
