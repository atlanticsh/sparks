# sparks

Run machine code from other CPU architectures as WebAssembly, in the
browser first. Written in Rust.

sparks decodes machine code, lifts it into one intermediate
representation (IR), optimizes it and compiles it to WebAssembly modules.
On top of that, `sparks-runtime` answers a Linux program's system calls
itself, with no kernel, so real Linux binaries run unmodified in a browser
tab.

```
RISC-V ──┐
AArch64 ─┼─► decoder ─► lifter ─► IR ─► optimizer ─► WebAssembly
x86-64 ──┘                         └──► reference interpreter
```

RISC-V (RV64GC) works today; AArch64 and x86-64 are the next inputs.
WebAssembly is the only output: a native backend (Cranelift) is paused
until the web product is done.

sparks was called OpenCPU until December 2026.

## Crates

| Crate | License | Purpose |
|---|---|---|
| [`sparks`](crates/sparks) | Apache-2.0 | The translator: `ir`, `riscv` (decoder, disassembler, lifter), `opt`, `interp` (the reference interpreter) and `wasm` (the backend) |
| [`sparks-runtime`](crates/sparks-runtime) | AGPL-3.0-only or commercial | Linux programs on sparks: ELF loader, system calls, in-memory file system, processes, signals, terminal, network, images and snapshots |
| `sparks-cli` (not published) | AGPL-3.0-only | Atlantic's internal tool: run and debug programs on this machine, and build images and snapshots |

## Status

Early development. The RISC-V path works end to end: static musl C
programs, BusyBox's shell with pipes, processes and signals, and Alpine's
dynamically linked Python, Ruby and Go. The official riscv-tests suites
`rv64ui`, `rv64um`, `rv64ua`, `rv64uf`, `rv64ud` and `rv64uc` pass. Hot
code is compiled to WebAssembly and run by the browser's engine (or by
wasmtime in tests and the internal tool): integer code runs within 3× of
qemu-riscv64.

Run a RISC-V Linux executable on this machine:

```sh
cargo run --release -p sparks-cli -- run program.elf [args...]
```

Add `--strace` before the program to see its system calls, and
`--image root.tar` to give it a file system from a tar archive (the program
can then be a path inside it, like `/bin/busybox`).

In the browser, sparks runs through Atlantic's runtime and the
`@atlanticsh/sparks` SDK: the WebAssembly bindings, the image registry,
the network gateway and the playground are Atlantic's products, developed
apart from this repository.

## Documentation

- [Project vision](docs/vision.md)
- [CPU requirements for the IR](docs/cpu-requirements.md)
- [Roadmap](docs/roadmap.md)

## License

- **`sparks`** (the translator): [Apache-2.0](LICENSE-APACHE).
- **`sparks-runtime` and `sparks-cli`**: [AGPL-3.0-only](LICENSE-AGPL), or a
  commercial license from Atlantic.

See [LICENSING.md](LICENSING.md) for details and [CONTRIBUTING.md](CONTRIBUTING.md)
for the contributor license agreement.
