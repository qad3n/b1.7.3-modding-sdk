pub mod abi;
#[cfg(feature = "data")]
pub mod data;
pub mod handshake;
pub mod identifier;
pub mod rules;
pub mod spec;
pub mod wire;

pub use identifier::Identifier;

/// mods load on an equal or newer minor
pub const API_MAJOR: u32 = 2;
pub const API_MINOR: u32 = 11;
