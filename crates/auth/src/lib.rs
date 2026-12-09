//! Standalone authentication primitives for LifeFlow.
//!
//! This crate is intentionally not wired into the HTTP API. It provides password
//! credential handling and session lifecycle abstractions; persistence is supplied
//! by an adapter implementing the repository traits.

pub mod credential;
pub mod error;
pub mod session;

pub use error::AuthError;
