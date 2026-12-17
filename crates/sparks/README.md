# sparks

Translate machine code from other CPU architectures to WebAssembly: the
translator under [sparks](https://github.com/atlanticsh/sparks).

| Module | What it is |
|---|---|
| `ir` | The intermediate representation every guest lifts to: blocks, typed values, operations, terminators, register tables |
| `riscv::decode` | RV64GC decoder and disassembler, checked against `llvm-mc` |
| `riscv::lift` | RISC-V instructions to the IR; the official riscv-tests pass |
| `opt` | Optimization passes: register forwarding, constant folding, dead writes and dead code, keeping faults precise |
| `interp` | The reference interpreter, kept simple because the WebAssembly backend is tested against it |
| `wasm` | The backend: IR blocks to WebAssembly modules, with registers in locals and tail calls between blocks |

RISC-V is the guest today; AArch64 and x86-64 come next, as modules behind
features. WebAssembly is the only output.

The crate is `no_std` (it uses `alloc`) and has one dependency,
`rustc_apfloat`, for IEEE 754 arithmetic that does not depend on the host.

Running Linux programs on top of it (system calls, files, processes,
images, snapshots) is [`sparks-runtime`](../sparks-runtime)'s job.

Until December 2026 these modules were the crates `opencpu-ir`,
`opencpu-decode-riscv`, `opencpu-lift-riscv`, `opencpu-opt`,
`opencpu-interp` and `opencpu-backend-wasm`.

## License

[Apache-2.0](LICENSE).
