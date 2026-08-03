# hexd-viewer

A small Rust utility that prints a hexadecimal dump of a binary file with byte offsets and an ASCII gutter. It reads through a `BufReader` in fixed-width chunks, so the file is not loaded into memory all at once.

Run it with:

```sh
cargo run -- file.bin --width 16
```

The accepted width range is 1..=64 bytes; the default is 16. Use `--help` for the full option list.

Source: https://github.com/an7783/hexd-viewer
