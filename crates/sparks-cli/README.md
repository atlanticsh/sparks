# sparks-cli

The `sparks` command, part of [sparks](https://github.com/atlanticsh/sparks):
run RISC-V Linux programs on this machine, and build the images and
snapshots that sparks loads, in the browser or here.

```sh
cargo install sparks-cli
```

## Commands

```sh
sparks run program.elf [ARGS...]                  # a RISC-V 64-bit Linux executable (RV64GC)
sparks run --image root.tar /bin/busybox sh       # with a file system from a tar archive
sparks image -o root.img root.tar                 # an image: files read on demand, in pieces
sparks snapshot --image root.img -o py.snap /usr/bin/python3
sparks run --image root.img --snapshot py.snap    # start where the snapshot stopped
```

- `run` translates the program with sparks: blocks are interpreted, and
  hot ones compiled to WebAssembly and run by wasmtime. The program sees
  an in-memory file system (`/dev`, `/tmp`, `/home`, `/etc`, `/proc`)
  plus the contents of `--image`, and this machine's network (as in
  qemu's user mode: `10.0.2.2` is this machine). `--strace` prints every
  system call, `--stats` the instructions, blocks and speed, and
  `-p PORT:GUEST_PORT` lets this machine reach a server in the guest.
- `image` turns a tar archive into an image: an index of the tree, read
  at once, and the files' contents in compressed chunks, read only when
  a program needs them (by a browser, with HTTP range requests).
- `snapshot` runs a program on a virtual terminal until it waits for
  the keyboard (a shell or a language's prompt), then saves the whole
  system, so `run --snapshot` starts there in milliseconds.

`sparks --help` lists every option.

The same images and snapshots run in the browser through Atlantic's SDK.
Pushing an image to Atlantic's registry from here is planned.

## License

[AGPL-3.0-only](LICENSE), or a commercial license from Atlantic (see the
repository's `LICENSING.md`).
