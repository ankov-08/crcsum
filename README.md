# crcsum

crcsum is a small Rust command-line tool for computing CRC32 and Adler-32 checksums of files. It uses only the standard library and keeps the implementation short enough to read in one sitting.

## Quick start

Build the binary and checksum a known input:

```sh
cargo build --release
printf '123456789' > sample.bin
./target/release/crc sample.bin --algo crc32
```

The command prints one line with the algorithm name, the checksum, and the file path:

```
crc32  cbf43926  sample.bin
```

For Adler-32, pass the other algorithm name:

```sh
./target/release/crc sample.bin --algo adler32
```

Output:

```
adler32  091e01de  sample.bin
```

## How it works

The binary reads the whole file into memory, then sends the bytes to one of two functions:

- `crc32` uses the reflected polynomial `0xEDB88320` and returns the standard CRC-32/ISO-HDLC value.
- `adler32` uses modulus `65521` and returns the standard Adler-32 value.

Both functions return a `u32`. The CLI formats the result as eight lowercase hexadecimal digits so leading zeroes are visible.

The output format is intentionally simple: one line per file, with two spaces between fields.

## Options

- `<file>`: input path. Exactly one file is accepted.
- `--algo <name>`: `crc32` (default) or `adler32`. The name is case-insensitive.
- `-h`, `--help`: print usage and exit.

Exit status is `0` on success and `2` for usage errors or unreadable files.

## Project layout

- `src/main.rs`: argument parsing, file reading, and output formatting.
- `src/checksum.rs`: CRC32 and Adler-32 implementations plus unit tests.
- `tests/vectors.rs`: standard checksum vectors and parser checks.
- `Cargo.toml`: package metadata and the fixed `crc` binary name.

## Development and tests

Run the test suite with:

```sh
cargo test
```

The tests cover known vectors, empty input, and mixed-case algorithm names. The crate has no dependencies and no build script.

## Limitations and license

Files are read into memory, so very large inputs need enough free RAM. The tool does not support recursive directory walking, stdin input, or checksum verification against a saved value.

MIT. See [LICENSE](LICENSE).

Source: https://github.com/ankov-08/crcsum
