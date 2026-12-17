# AGENTS.md

Guidance for AI coding agents (and humans) working in this repository.

## What this is

sparks (called OpenCPU until December 2026) runs machine code from other
CPU architectures as WebAssembly, in the browser first: **decoder → lifter
→ IR → optimizer → WebAssembly**, with a reference interpreter. WebAssembly
is the only output; the Cranelift native backend is paused. Three crates,
all published on crates.io:

- **`sparks`** (Apache-2.0, `no_std`): the translator, as modules (`ir`,
  `riscv::{decode, lift}`, `opt`, `interp`, `wasm`).
- **`sparks-runtime`** (AGPL-3.0 or commercial): runs one RISC-V Linux
  program, answering its system calls itself (no kernel), with an in-memory
  file system, processes, pipes, signals, a terminal, images and snapshots.
  It is the base of a product that runs real Linux binaries (Alpine
  riscv64 packages) in the browser, unmodified. System mode (a full
  RISC-V `virt` machine booting Linux) is planned in the same crate.
- **`sparks-cli`** (AGPL-3.0 or commercial): the `sparks` command, to run
  programs on this machine (on wasmtime) and build images and snapshots.

The guest ISA today is RV64GC; AArch64 and x86-64 are the next inputs,
added as modules behind features once their code exists (no placeholders).
Node.js is not emulated: it will run on the browser's V8 with a
JS layer over the user-mode file system and process table.

Read the [roadmap](docs/roadmap.md) for the engine's current state, what
comes next, the completed work (U, P, machines) and the backlog, and the
[project vision](docs/vision.md) for direction.

sparks is the open source project and product. Atlantic maintains it and
runs company systems around it (accounts, billing, usage, the image
registry, the network gateway), plus the SDK and the browser runtime, in
private repositories with their own roadmaps. None of those are part of
this repository, and nothing here may depend on them.

## Layout

| Path | Contents |
|---|---|
| `crates/sparks/src/ir` | The IR: blocks, values, operations, register tables |
| `crates/sparks/src/riscv` | RV64GC decoder and disassembler (`decode`), RISC-V → IR lifter (`lift`) |
| `crates/sparks/src/interp` | Reference IR interpreter, `Memory` trait |
| `crates/sparks/src/opt` | IR optimizer (forwarding, folding, dead writes and code) |
| `crates/sparks/src/wasm` | IR → WebAssembly modules (the JIT's code generator) |
| `crates/sparks/tests` | riscv-tests, lifter programs, differential (reference model and JIT under wasmtime) and `llvm-mc` tests |
| `crates/sparks-runtime` | User mode: ELF loader, syscalls, memory, fs, processes, signals, tty, network, images, snapshots |
| `crates/sparks-cli` | The `sparks` command (`sparks run [--image TAR] [--cwd DIR] [-p PORT:GUEST] [--stats] [--strace] PROGRAM`, `sparks run --snapshot FILE`, `sparks snapshot -o FILE PROGRAM`, `sparks image -o FILE.img ARCHIVE.tar`); Atlantic's image pipeline and benchmarks call it too |
| `docs/` | Vision, CPU requirements of the IR, roadmap (current state, next, completed work, backlog) |
| `linkedin/` | Local marketing drafts, gitignored: never commit or edit |

## Commands

```sh
cargo build --workspace
cargo test --workspace                       # fast; optional suites skip themselves
cargo clippy --workspace --all-targets       # must be clean
cargo fmt --all                              # run before committing
cargo build --release -p sparks-runtime --target wasm32-unknown-unknown  # the runtime must keep building for the browser
```

The browser runtime (the WebAssembly bindings), the image recipes, the
network gateway, the playground and the benchmarks moved to Atlantic's
private repositories on 2026-12-09; this repository no longer has them in
any commit. Atlantic's browser runtime uses `sparks-runtime`'s machine API
(`Process::boot`, `spawn`, channels, reports), and its image pipeline
uses the `sparks` command's output (`sparks image:`, `sparks snapshot:`):
keep them compatible, or say what changes in the changelog.

Run the slow suites in release mode. Optional suites need programs that are
**downloaded, never committed** (GPL/PSF licensed); they skip unless the
variable is set, and fail if the `REQUIRE` variant is set:

| Suite | Fetch | Variables |
|---|---|---|
| BusyBox | `crates/sparks-runtime/tests/busybox/fetch.sh DIR` | `SPARKS_BUSYBOX=DIR/busybox`, `SPARKS_REQUIRE_BUSYBOX=1` |
| Python 3 (Alpine) | `crates/sparks-runtime/tests/python/fetch.sh DIR` | `SPARKS_PYTHON=DIR/python.tar`, `SPARKS_REQUIRE_PYTHON=1` (about 60 s in release) |
| Ruby (Alpine, ~9 MB) | `crates/sparks-runtime/tests/ruby/fetch.sh DIR` | `SPARKS_RUBY=DIR/ruby.tar`, `SPARKS_REQUIRE_RUBY=1` |
| Go (Alpine, ~54 MB) | `crates/sparks-runtime/tests/go/fetch.sh DIR` | `SPARKS_GO=DIR/go.tar`, `SPARKS_REQUIRE_GO=1` |
| Encodings vs. LLVM | needs `llvm-mc` | `LLVM_MC`, `SPARKS_REQUIRE_LLVM_MC=1` |
| Differential fuzzing | — | `SPARKS_DIFF_CASES`, `SPARKS_DIFF_WORDS` (more cases) |
| Optimizer / JIT vs. interpreter | — | `SPARKS_OPT_CASES`, `SPARKS_JIT_CASES` (more cases) |

Ask before downloading anything new, and say what, from where and how big.

## How tests work

- **Expected outputs come from real Linux behavior**, recorded under
  `qemu-riscv64`, never written by hand or guessed. To add a user-mode check,
  write a C program in `crates/sparks-runtime/tests/programs/`, add it to
  `build.sh` (which builds it with clang + Alpine's musl and records
  `.out`/`.status` with qemu), and compare in `tests/run.rs`. The `.elf`,
  `.out` and `.status` files are committed; `build.sh` documents the needed
  `MUSL` and `COMPILER_RT` packages.
- When a program's output differs between qemu and sparks, sparks is wrong
  unless the difference comes from the host (qemu shows host paths in
  `/proc/self/exe`, for example); avoid printing such values.
- Lifter changes are checked by the official riscv-tests
  (`crates/sparks/tests/riscv-tests/build.sh`), the differential
  test against an independent reference model, and `llvm-mc` encodings.
- `TestHost` in `tests/run.rs` has a deterministic clock and randomness.
- The JIT is tested three ways: `sparks`'s differential test (`tests/differential.rs`)
  (random blocks compiled and run under wasmtime against the interpreter),
  the `*_jit` variants of the user-mode tests (every block compiled from
  its first run; they need the `wasmtime` feature, which a workspace build
  turns on through the CLI), and Atlantic's runtime in a browser (in its
  own repository).

## Code conventions

- Rust 2024, `#![forbid(unsafe_code)]` in every crate; keep it that way.
- `sparks` is `no_std` + `alloc`. Its interpreter favors clarity, since it
  is the reference the JIT is tested against. Speed comes from the JIT
  (roadmap P2-P4), not from making the interpreter clever.
- Write code, comments, documentation and commit messages in **English**.
- Doc comments explain *why* and the Linux behavior being matched; system
  calls note where they deliberately differ from Linux.
- Unknown system calls return `-ENOSYS`; unsupported flags return `-EINVAL`
  rather than being silently misinterpreted.
- Nothing may block the host: a system call that must wait returns
  `SyscallResult::Block` and is retried; the host is only reached through the
  `Host` trait (this is what makes the browser possible).
- Keep docs in step with code: the crate README's feature list,
  `tests/programs/README.md`, and `docs/roadmap.md` (mark accepted
  stories ✅ with measured numbers, not estimates, and keep its
  current-state table true).
- Benchmarks: compare old and new builds alternately on the same machine;
  the development machine is often busy, so single absolute timings mislead.

## Licensing

- `sparks` (the translator): **Apache-2.0**.
- `sparks-runtime` and `sparks-cli`: **AGPL-3.0-only**, also sold under a
  commercial license; contributions need the CLA (see
  [LICENSING.md](LICENSING.md) and [CONTRIBUTING.md](CONTRIBUTING.md)).
- Prefer a module (behind a feature if optional) to a new crate: the
  project publishes as few crates as possible. A new crate, if ever
  needed, takes the license of its group: set `license` in its
  `Cargo.toml` and copy the matching text to its `LICENSE` file.
- Never commit third-party binaries whose license requires it to be
  distributed with sources (BusyBox, Python, Alpine packages); fetch them
  with scripts. musl and compiler-rt are linked into the test programs under
  their permissive licenses, credited in `tests/programs/README.md`.

## Versions and changelogs

- Every crate has a `CHANGELOG.md`, and the repository has one for the
  project as a whole (example, benchmarks, docs, licensing, releases).
  Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), in
  English.
- Every change that a user of a crate or of the project would notice gets
  an entry under `## [Unreleased]` in the changelogs it touches, in the
  same commit: `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`,
  `Security`. Internal refactors and tests alone do not need one.
- Crates are versioned independently with Semantic Versioning. While in
  0.x, a breaking change bumps the minor version (0.1 → 0.2) and anything
  else the patch version. Do not add placeholder crates or empty modules
  to reserve names.
- A crate's `version` in `Cargo.toml` is its last released version, and
  the `[workspace.dependencies]` entries must match it. Bump it only when
  releasing: move the `Unreleased` entries under the new version and
  date, update the root changelog's crate table, and tag the release
  (`vX.Y.Z` for the project). Releasing and publishing to crates.io or npm
  happen only when the user asks.

## Git

- Commit only when asked; push only when asked. Work on `main` unless told
  otherwise.
- Commit messages: imperative subject in English ("Add on-demand guest
  memory with areas and permissions"), then a body describing what changed
  and why, with measured results when relevant.
- Do not commit build products (`target/`, and `*.tar`, `*.img` and
  `*.snap`, which hold GPL BusyBox, Python and Alpine packages), core
  dumps, or anything in `linkedin/`.
