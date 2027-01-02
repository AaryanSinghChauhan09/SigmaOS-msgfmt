# SigmaOS-msgfmt — Development Plan

> **Last Updated:** 2027-01-02 · **Domain:** CLI Utilities, Coreutils, Developer Tools & Libraries · **Maturity:** `Stable`

## 1. Current State & Contract

- **Description:** msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21)
- **Language / Scope:** `Rust` (2 source files, 883 non-empty LOC, 1 test files)
- **Provides:** `msgfmt`, `sigmaos-msgfmt`
- **Depends On:** None declared
- **Test Evidence:** cargo test: 10 unit + 4 CLI tests green; .mo output byte-identical vs msgfmt 0.21 across fixtures (hash sizes N=1..32, context/plural/fuzzy/escapes, multi-input merge); clippy -D warnings clean; fmt clean

## 2. Open-Source OS Parity Benchmarks

External distributions are referenced strictly as engineering benchmarks; shipped `SigmaOS-msgfmt` code and docs remain 100% SigmaOS-branded (`GPL-3.0-or-later`).

- **Fleet Domain Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **Debian / Stable Baseline:** Debian `coreutils` / `util-linux` / `debianutils` and GNU (`gitGNU`) `binutils`/`gcc`/`gdb`/`make`/`autotools` POSIX/SUSv4 flag, exit-code, and manpage discipline
- **Cross-Distro Inspiration:** Linux Mint clear human-readable diagnostics, `--help`/`--json` consistency, and safe defaults
- **Domain Engineering Rule:** Stream large inputs with bounded memory, decouple `lib.rs` from `main.rs`, and test invalid flags/pipes.

## 3. Phased Development Roadmap

### Phase 1 — Active Milestone
- msgunfmt (.mo -> .po decompiler); msgcmp catalog comparison; -j jobs parallelism; --check-domain header validation

### Phase 2 — Open-Source OS Parity & Hardening
- Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

### Phase 3 — Fleet Integration & Release Readiness
- Keep `COMPONENT.toml` (`provides`/`depends_on`) and `tools-sigmaos.sh` synced with `SigmaOS/COMPONENTS.toml`.
- Maintain AAA + FIRST unit and `tests/` CLI integration tests (including deterministic failure-path tests).
- Sync `STATUS.md`, `CHANGELOG.md`, and `wiki/` to `origin/main` and `<repo>.wiki.git`.

## 4. Verification Gate

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

## 5. See Also

- [Home](Home.md)
- [README](../README.md) · [STATUS](../STATUS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [Future Plan: Linux & BSD Parity](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Future-Plan-Linux-and-BSD-Parity)
- [Competitor Parity & Gap Matrix](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki/Competitor-Parity-And-Gap-Matrix)
