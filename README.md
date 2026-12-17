<p align="center">
  <img src="assets/sparks-banner.jpg" alt="sparks" width="880">
</p>

<p align="center">
  <b>Real Linux software, running in the browser.</b><br>
  Python, Ruby, Go, Git, a shell: unmodified, on the user's own device,<br>
  isolated by the browser's sandbox. No server runs them.
</p>

---

sparks is an open source runtime that runs Linux programs inside a
browser tab. You give it a program and an image (a file system with
Python, say), and it runs there, in a Web Worker, as WebAssembly: the
same binaries Alpine Linux ships, not ports or reimplementations.

Playgrounds, courses, code judges, sandboxes for generated code and
developer tools usually start a container on a server for every
session. With sparks, that work runs on the visitor's machine, which
already has the CPU to spare: nothing to provision, no session to pay
for, and nothing leaves the page unless the program asks for the network.

## What runs today

- **Languages and tools**: Python 3.14, Ruby, Go, C (with tcc), Git,
  bash, vim, sqlite3 and BusyBox, from Alpine Linux's riscv64 packages.
- **A real Linux userland**: processes with `fork` and `exec`, pipes,
  signals and job control, threads, terminals, users and permissions,
  dynamic linking, a file system that watches for changes.
- **Images read on demand**: a program starts before its image is
  downloaded; only the pieces it touches are fetched.
- **Snapshots**: a language's prompt is saved already started, so Python
  answers its first command in a browser in about a quarter of a second.
- **Network**: programs reach the internet over HTTP and HTTPS through a
  gateway (browsers cannot open sockets), and a server running inside
  the guest opens in another tab.
- **Speed**: hot code is compiled to WebAssembly as it runs. Integer code
  takes about 3× qemu's time on this machine and about 7× (median) in a
  browser; making that smaller is ongoing work.

## Use it

In a web page or in Node, through Atlantic's SDK (published today as
[`opencpu`](https://www.npmjs.com/package/opencpu) on npm, becoming
`@atlanticsh/sparks`):

```ts
import { Computer } from 'opencpu'

const computer = await Computer()
const result = await computer.run({
  image: 'python',
  command: ['python3', '-c', 'print(2 + 2)'],
})
console.log(result.stdout) // "4\n"
```

On your machine, with the `sparks` command (until the first release,
`cargo run --release -p sparks-cli --` in this repository):

```sh
cargo install sparks-cli
sparks run --image root.tar /bin/busybox sh    # a program, with its file system
sparks image -o root.img root.tar              # an image read in pieces
sparks snapshot --image root.img -o py.snap /usr/bin/python3
```

## How it works

sparks translates machine code instead of emulating it one instruction
at a time. Guest code is decoded, lifted into one intermediate
representation, optimized, and compiled to WebAssembly, which the
browser's engine runs. On top of the translator, `sparks-runtime` is
the operating system the program sees: it answers Linux system calls
itself, with no kernel, and reaches the outside world only through the
host (the browser, or this machine).

```
RISC-V ──┐
AArch64 ─┼─► decoder ─► lifter ─► IR ─► optimizer ─► WebAssembly
x86-64 ──┘                                                │
                                                          ▼
                     sparks-runtime: Linux system calls, files, processes,
                     network, images and snapshots, in a Web Worker
```

RISC-V (RV64GC) runs today; AArch64 and x86-64 are the next inputs, so
more of the software that exists runs unchanged. WebAssembly is the only
output: everything goes into running well in the browser.

## Crates

| Crate | License | What it is |
|---|---|---|
| [`sparks`](crates/sparks) | Apache-2.0 | The translator: decoders and lifters, the IR, the optimizer, a reference interpreter and the WebAssembly backend |
| [`sparks-runtime`](crates/sparks-runtime) | AGPL-3.0-only or commercial | Linux on sparks: ELF loader, system calls, file system, processes, signals, terminals, network, images and snapshots |
| [`sparks-cli`](crates/sparks-cli) | AGPL-3.0-only or commercial | The `sparks` command: run programs on this machine, build images and snapshots |

## Status

Early development, moving fast. The official riscv-tests suites pass,
and every Linux behavior is checked against the same program under
qemu-riscv64. See the [roadmap](docs/roadmap.md) for what works, what is
next and the measured results.

sparks was called OpenCPU until December 2026.

## sparks and Atlantic

sparks is an open source project and product, maintained by
[Atlantic](https://atlantic.sh). This repository holds the whole
project: the translator, the runtime and the command line. Atlantic also
runs company systems around it (accounts, billing, usage, the image
registry and the network gateway) and develops the SDK; those are not
parts of sparks. sparks runs without them, and the SDK and the `sparks`
command use them when asked to: to download or push images, or to reach
the network from a browser.

## Documentation

- [Vision](docs/vision.md): what sparks is for and where it is going
- [Roadmap](docs/roadmap.md): current state, next work, measured results
- [CPU requirements for the IR](docs/cpu-requirements.md): what each guest architecture needs from the translator
- [Contributing](CONTRIBUTING.md)

## License

- **`sparks`** (the translator): [Apache-2.0](LICENSE-APACHE).
- **`sparks-runtime` and `sparks-cli`**: [AGPL-3.0-only](LICENSE-AGPL), or a
  commercial license from Atlantic.

See [LICENSING.md](LICENSING.md) for details and [CONTRIBUTING.md](CONTRIBUTING.md)
for the contributor license agreement.
