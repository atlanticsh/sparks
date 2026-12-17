# sparks vision

> The direction of sparks, the engine (December 2026). sparks was called
> OpenCPU until December 2026. Items listed under **Open questions** are
> still undecided.

## In one sentence

**sparks is open infrastructure written in Rust that runs machine code
from other CPU architectures as WebAssembly, in the browser first.**

On top of the translator, sparks runs Linux programs: `sparks-runtime`
answers a program's system calls itself, with no kernel, so real Linux
binaries (Alpine's riscv64 packages, for example) run unmodified in a
browser tab. A system mode that boots a whole Linux machine is planned.

## Why

Running unmodified Linux software inside a browser, at acceptable speed
and with the browser's sandbox as isolation, lets work that today needs a
server (playgrounds, teaching, sandboxes, development tools) run on the
user's own device. sparks is the engine that makes it possible; products
built on it, such as Atlantic's runtime and its `@atlanticsh/sparks` SDK,
carry their own terms.

## Web first

sparks has many inputs and one output:

- **Inputs:** RISC-V (RV64GC) today; AArch64 and x86-64 next. More guest
  architectures widen what the browser can run.
- **Output:** WebAssembly only. The browser is the product, so every
  optimization goes into the WebAssembly backend. A native backend
  (Cranelift) is paused, not dropped: it can come back once the web
  product is done.

Outside the browser, the same WebAssembly runs under wasmtime: in the
`sparks` command (to run programs and build images on a developer's
machine) and in the tests. There is no separate native runtime.

## The layers

```
┌──────────────────────────────────────────────────────────────────────┐
│ Products: Atlantic's browser runtime, SDK, registry and playground   │
└──────────────────────────────────┬───────────────────────────────────┘
┌──────────────────────────────────┴───────────────────────────────────┐
│ sparks-runtime (AGPL-3.0 or commercial)                              │
│ ELF loader · Linux system calls · file system · processes · network  │
│ images (on-demand) · snapshots · system mode (planned)               │
└──────────────────────────────────┬───────────────────────────────────┘
┌──────────────────────────────────┴───────────────────────────────────┐
│ sparks (Apache-2.0)                                                  │
│ decoder ─► lifter ─► IR ─► optimizer ─► WebAssembly backend          │
│ (per ISA: riscv; aarch64, x86 next)        └─► reference interpreter │
└──────────────────────────────────────────────────────────────────────┘
```

The **IR** is the most valuable part of the translator: each new guest
architecture needs a decoder and a lifter, and gets the optimizer and the
WebAssembly backend for free.

### Crates

Three crates are published, each a set of modules rather than a family
of small crates:

| Crate | Modules |
|---|---|
| `sparks` | `ir`, `riscv::{decode, lift}`, `opt`, `interp`, `wasm`. Guest architectures will be modules behind features (`aarch64`, `x86`) once their code exists |
| `sparks-runtime` | User mode today; system mode later, in the same crate |
| `sparks-cli` | The `sparks` command: run programs on this machine, and build images and snapshots (pushing them to Atlantic's registry is planned) |

The license follows the boundary: the translator is permissive, so anyone
can build on it; the runtime, which turns it into a product, and the
command that links it are copyleft or commercial.

### sparks and Atlantic

sparks is the open source project and product. Atlantic, which maintains
it, also runs company systems around it: accounts, billing, usage, the
image registry and the network gateway. Those are not parts of sparks:
sparks runs without them, and the SDK and the `sparks` command are their
clients.

### Images

`sparks-runtime` runs its own image format: a file system read on demand,
in pieces, plus snapshots that resume a program where it stopped (a
language's prompt, already warm). Images are planned to come from OCI
images as well, so Dockerfiles and existing registries work; the runtime
will still only run its own format, converted from OCI at the edge.

## Open questions

1. ~~Core license~~. Decided on Apache-2.0 for `sparks` and AGPL-3.0 plus
   commercial licensing for `sparks-runtime`. Drafting the commercial
   agreement and contributor license agreement with a lawyer is still
   pending. See [LICENSING.md](../LICENSING.md).
2. When do AArch64 and x86-64 start, and in which order? Both are in the
   [roadmap's backlog](roadmap.md#backlog).
3. When does system mode start?

For CPU details that inform the IR design, see the
[CPU requirements](cpu-requirements.md). For the engine's work, see the
[roadmap](roadmap.md).
