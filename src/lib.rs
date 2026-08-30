#![no_std]

//! Shared metadata and pure helpers for the Longan Nano hardware examples.
//!
//! Firmware lives in `examples/`. This library deliberately has no firmware
//! dependency, so its conversion helpers and coverage manifest can be tested
//! on a development computer.

pub mod board;
pub mod manifest;
pub mod util;
