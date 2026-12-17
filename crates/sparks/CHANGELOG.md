# Changelog

All notable changes to `sparks` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the crate
uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

`sparks` 0.1.0 on crates.io only reserved the name. The translator inside
it was six crates until December 2026; their histories follow this
crate's own, under [Before the merge](#before-the-merge).

## [Unreleased]

### Changed

- **The translator is one crate.** `opencpu-ir`, `opencpu-decode-riscv`,
  `opencpu-lift-riscv`, `opencpu-interp`, `opencpu-opt` and
  `opencpu-backend-wasm` are now the modules `sparks::ir`,
  `sparks::riscv::decode`, `sparks::riscv::lift`, `sparks::interp`,
  `sparks::opt` and `sparks::wasm`, with the same APIs. Replace
  `opencpu_ir::` with `sparks::ir::`, `opencpu_lift_riscv::` with
  `sparks::riscv::lift::`, and so on.
- WebAssembly is the only backend. RISC-V is the only guest today;
  AArch64 and x86-64 will be modules behind features once their code
  exists.
- The test variables are `SPARKS_REQUIRE_LLVM_MC`, `SPARKS_DIFF_WORDS`,
  `SPARKS_DIFF_CASES`, `SPARKS_OPT_CASES` and `SPARKS_JIT_CASES`
  (`OPENCPU_*` before).

## [0.1.0] - 2026-12-16

### Added

- The name on crates.io (a placeholder program).

## Before the merge

### `opencpu-ir`

### [0.4.0] - 2026-12-03

#### Changed

- License: Apache-2.0 (was MIT).

### [0.3.0] - 2026-12-03

#### Added

- A `Float` operation with IEEE 754 semantics on bit patterns, an explicit
  rounding mode and the exception flags in its result, with
  `FloatFormat`, `FloatOp` and `RoundingMode`.

### [0.2.0] - 2026-12-02

#### Added

- Atomic read-modify-write and compare-and-swap operations with a memory
  order.
- A `misaligned_access` trap.

### [0.1.0] - 2026-12-02

The first functional version: the intermediate representation that guest
instructions are lifted to.

#### Added

- Blocks of guest instructions with typed, block-local SSA values.
- Integer, memory, fence and trap operations, and five terminators.
- A builder that type-checks every operation, `Block::validate` for blocks
  built by other means, and a readable text format for printing blocks.
- Division by zero and `MIN / -1` are left undefined, as preconditions
  the lifter must rule out.

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).

### `opencpu-decode-riscv`

### [0.3.0] - 2026-12-03

#### Changed

- License: Apache-2.0 (was MIT).

### [0.2.0] - 2026-12-03

#### Added

- F and D extensions: single- and double-precision loads, stores,
  arithmetic, fused multiply-add, sign injection, min/max, comparisons,
  classification, conversions and moves, and the compressed
  floating-point loads and stores.
- Zicsr: the CSR instructions.
- Checked against llvm-mc on 2 million random 32-bit words and on every
  16-bit parcel.

### [0.1.0] - 2026-12-02

#### Added

- M extension: the 13 multiplication and division instructions.
- A extension: LR/SC and the 18 AMOs, with their `aq`/`rl` ordering bits.
  All 89 RV64IMA + Zifencei mnemonics agree with llvm-mc.

### [0.0.1] - 2026-12-02

The first functional version, published on crates.io.

#### Added

- RV64I and Zifencei decoder. Instructions decode into format-grouped
  variants with sign-extended immediates and byte offsets.
- Disassembly in llvm-mc's no-aliases syntax.
- A `DecodeError` for each kind of bad encoding: compressed, truncated,
  over-long and illegal.
- Reserved `fence`/`fence.i` fields are ignored, and `ori` with `rd = x0`
  decodes as a HINT, as the specification requires.
- C extension (RV64C without the D-extension loads and stores): 16-bit
  instructions decode to the base instruction they expand to, with length
  2. Reserved encodings are rejected and HINTs decode as no-ops. All 49,152
  compressed parcels agree with llvm-mc's expansion.
- `no_std`, no dependencies, builds for `wasm32`.

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).

### `opencpu-lift-riscv`

### [0.5.0] - 2026-12-03

#### Changed

- License: Apache-2.0 (was MIT).

### [0.4.0] - 2026-12-03

#### Added

- F and D extensions: `f0`-`f31` and `fcsr`, NaN-boxed singles, the
  dynamic rounding mode (illegal instruction on a bad `frm`), and
  exception flags accumulated into `fflags`.
- Zicsr: the `fflags`, `frm`, `fcsr`, `cycle`, `time` and `instret` CSRs.
- Tests: the official rv64uf and rv64ud suites pass (111 riscv-tests in
  all), and `fpdiff`, 3,000 random floating-point instructions in every
  rounding mode, matches qemu-riscv64 bit for bit, flags included.

### [0.3.0] - 2026-12-02

#### Added

- M extension: RISC-V division semantics (division by zero, `MIN / -1`)
  built with selects around the IR's undefined cases.
- A extension: LR/SC emulated with compare-and-swap over three
  reservation registers appended to the register table; misaligned
  atomics trap.
- Tests: the official rv64um and rv64ua suites pass (88 riscv-tests in
  all).

### [0.2.0] - 2026-12-02

#### Added

- C extension: the real instruction length for the next pc, link
  addresses and exits. With C, jump targets are always 2-byte aligned, so
  misaligned-fetch exceptions cannot occur.
- Tests: the official rv64ui and rv64uc suites (56 tests, pinned commit)
  are built for Linux user mode and pass; the differential test covers
  compressed instructions.

### [0.1.0] - 2026-12-02

The first functional version: RV64I lifted to OpenCPU IR blocks.

#### Added

- RV64I and Zifencei: `x0` resolved, call/return hints marked, fences
  mapped to the weakest IR ordering, and blocks ending precisely before
  an undecodable instruction. `fence.i` asks the runtime to drop cached
  translations.
- Tests: a differential test of the lifter and interpreter against an
  independent RV64I reference model over 200,000 random instructions.

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).

### `opencpu-interp`

### [0.4.1] - 2026-12-05

#### Added

- `eval` and `float` are public, so that other tools (the optimizer's
  constant folding, the JIT's helpers) give operations exactly the
  interpreter's meaning.
- `RegFile::set_bytes`, to load every register from raw bytes.

### [0.4.0] - 2026-12-03

#### Added

- `Memory::load` and `Memory::store`: sized fast paths that memories can
  override, used by the interpreter for accesses of up to 8 bytes.

#### Changed

- License: Apache-2.0 (was MIT).

### [0.3.0] - 2026-12-03

#### Added

- Floating point in software with `rustc_apfloat` (LLVM's APFloat) and an
  exact square root, so results and flags never depend on the host FPU.
  Overflow under directed rounding, which APFloat does not flag, is
  detected with a wide-exponent format.

### [0.2.0] - 2026-12-02

#### Added

- Atomic read-modify-write and compare-and-swap, run as plain
  read-modify-write, since one guest thread runs at a time.

### [0.1.0] - 2026-12-02

The first functional version: the reference interpreter for OpenCPU IR.

#### Added

- `Interpreter`, which runs IR blocks against a `RegFile` laid out from
  the guest's register table and any guest memory implementing `Memory`.
- Precise faults: when an operation faults or traps, the register writes
  of the faulting instruction are undone.
- `FlatMemory`, a contiguous guest memory.

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).

### `opencpu-opt`

### [0.1.0] - 2026-12-05

#### Added

- `optimize`: register forwarding, constant folding and simplification
  (with the interpreter's own evaluation), dead register writes that keep
  faults precise, and dead code elimination. The interpreter runs the
  `cpu` and `fp` benchmarks 1.3× faster.

#### Changed

- License: Apache-2.0 (was MIT).

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).

### `opencpu-backend-wasm`

### [0.1.0] - 2026-12-05

#### Added

- `compile`: IR blocks to one WebAssembly module, a function per block,
  with registers in locals, tail calls between blocks through a
  per-process lookup table, helper imports for memory and floating point,
  and precise faults. `supported` tells which blocks it can compile. A
  differential test runs random blocks under wasmtime against the
  interpreter.

#### Changed

- License: Apache-2.0 (was MIT).

### [0.0.0] - 2026-12-02

#### Added

- The crate name, reserved on crates.io (no functionality).
