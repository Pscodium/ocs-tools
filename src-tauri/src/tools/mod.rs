//! Backend Rust das ferramentas nativas. Cada uma declara um manifest em
//! `manifests/` e só usa o que suas `permissions` liberam (`api::require`).

pub mod drop;
pub mod pin;
pub mod ports;
pub mod share;
