//! Tessera Grid — engine and UI for a cellular-automaton simulator.
//!
//! Everything except [`main`](../main.rs) lives here so that the engine can be
//! driven directly from unit tests, integration tests and benchmarks instead of
//! only through the `tessera` binary.
//!
//! The simulation itself ([`sim`], [`core`], [`automata`], [`rle`], [`export`])
//! has no UI dependency; [`app`] and [`cli`] are the two front-ends.

#[cfg(not(target_arch = "wasm32"))]
pub mod app;
pub mod automata;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
pub mod cli;
pub mod comparison;
pub mod core;
pub mod experiment;
pub mod export;
pub mod guided;
pub mod library;
pub mod parity;
pub mod patterns;
pub mod persist;
pub mod rle;
pub mod sim;
pub mod theme;
