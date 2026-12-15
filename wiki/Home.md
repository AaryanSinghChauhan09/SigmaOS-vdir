# SigmaOS-vdir

`SigmaOS-vdir` is the `vdir(1)` variant of the SigmaOS directory
listing engine: GNU `vdir` is `ls -l -b`, so this component wraps the
shared `sigmaos_ls` implementation with vdir's defaults (long format,
escape quoting) and its own `--help`/`--version` texts.

## What it does

`vdir [OPTION]... [FILE]...` lists directory contents in long format
with C-style escape quoting — identical to `ls -l -b` plus vdir's own
usage/version output. All `ls` options, formats, sorting, quoting,
colors, dereference modes, and diagnostics apply unchanged.

## Build & test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## See Also

- [SigmaOS-ls](https://github.com/AaryanSinghChauhan09/SigmaOS-ls) —
  the shared listing engine
- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet
  connector and registry
