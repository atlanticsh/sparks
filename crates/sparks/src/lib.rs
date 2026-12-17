//! sparks: run machine code from other architectures as WebAssembly.
//!
//! Guest instructions are decoded, lifted into one intermediate
//! representation, optimized and compiled to WebAssembly modules, for the
//! browser first. The guest architectures are RISC-V (RV64GC) today, with
//! AArch64 and x86-64 planned; the only output is WebAssembly.
//!
//! - [`ir`]: the intermediate representation every guest lifts to.
//! - [`riscv`]: the RISC-V decoder, disassembler and lifter.
//! - [`opt`]: optimization passes over the IR.
//! - [`interp`]: the reference interpreter. It favours clarity, because
//!   the WebAssembly backend is tested against it.
//! - [`wasm`]: the backend from the IR to WebAssembly modules.
//!
//! Running Linux programs (system calls, files, processes) on top of this
//! is `sparks-runtime`'s job.
//!
//! The crate is `no_std` (it uses `alloc`).

#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod interp;
pub mod ir;
pub mod opt;
pub mod riscv;
pub mod wasm;
