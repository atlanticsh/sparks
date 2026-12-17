# Licensing

sparks (called OpenCPU until December 2026) is split into two licensing
groups. Each crate states its license in its `Cargo.toml` and carries the
full text in its own `LICENSE` file.

## Translator: Apache-2.0

The `sparks` crate (the IR, decoders, lifters, optimizer, interpreter and
WebAssembly backend) is licensed under the
[Apache License 2.0](LICENSE-APACHE). Examples, benchmarks and
documentation are also Apache-2.0 unless a file says otherwise.

## Runtime: AGPL-3.0 or commercial

The crates that turn the translator into a running Linux environment are
licensed under the
[GNU Affero General Public License v3.0 only](LICENSE-AGPL):

| Crate | Role |
|---|---|
| `sparks-runtime` | Linux programs on sparks: system calls, processes, file system, images, snapshots |
| `sparks-cli` | Atlantic's internal tool (it links `sparks-runtime`); not published |

Anything that links these crates, including a WebAssembly build served to
browsers, is covered by the AGPL. In short: if you distribute it, or let
users interact with a modified version over a network, you must offer
them the complete corresponding source code of your work under the AGPL.

The crates published before the rename (`opencpu-*`) keep the licenses
they were published with.

## Atlantic's products

The browser runtime that Atlantic's SDK uses (the WebAssembly bindings,
formerly `opencpu-wasm` here), the image recipes, the network gateway and
the playground are Atlantic's proprietary products since 2026-12-09, kept
in a separate repository; the versions published here before that date
remain under the licenses they were published with.

### Commercial license

If you cannot meet the AGPL's terms (for example, to embed sparks in a
closed-source product or service), a commercial license from Atlantic is
available for these crates. Contact the maintainers through the
[repository](https://github.com/atlanticsh/sparks) to ask for one.

## Third-party software

Programs used in tests (BusyBox, Python and Alpine packages) keep their own
licenses. They are not part of the repository: scripts fetch them when needed.
See the README files next to those scripts.

## Contributions

Contributions require agreeing to the contributor license agreement described
in [CONTRIBUTING.md](CONTRIBUTING.md), so that the runtime crates can stay
available under both the AGPL and the commercial license.

This file summarizes the licenses; the license texts themselves are
authoritative.
