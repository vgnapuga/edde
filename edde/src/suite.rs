pub mod parameters {
    pub const VERSION: u8 = 1;

    pub const HANDSHAKE_PATTERN: &str = "Noise_KK_25519_AESGCM_SHA256";
    pub const HANDSHAKE_PROLOGUE: &[u8] = b"EDDE/1";
    pub const HANDSHAKE_KEY_SIZE: usize = 32;
}

pub mod algorithms {}
