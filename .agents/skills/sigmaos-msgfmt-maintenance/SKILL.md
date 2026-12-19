---
name: sigmaos-msgfmt-maintenance
description: "Maintain SigmaOS-msgfmt (i18n): msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21)"
---

# SigmaOS-msgfmt Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-msgfmt` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-msgfmt` · **Version:** `0.1.0` · **Category:** `i18n` · **Maturity:** `stable`
- **Primary Language:** `Rust` · **Source Files:** 2 (881 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Missing — enforce in crate root
- **Provides:** `msgfmt`, `sigmaos-msgfmt`
- **Depends On:** None declared
- **Test Evidence:** cargo test: 10 unit + 4 CLI tests green; .mo output byte-identical vs msgfmt 0.21 across fixtures (hash sizes N=1..32, context/plural/fuzzy/escapes, multi-input merge); clippy -D warnings clean; fmt clean
- **Next Milestone:** msgunfmt (.mo -> .po decompiler); msgcmp catalog comparison; -j jobs parallelism; --check-domain header validation

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/lib.rs`, `src/main.rs`

## 3. Domain Rules & Open-Source OS Parity (CLI Utilities, Coreutils, Developer Tools & Libraries)

- **Competitor Parity Benchmarks (Internal Reference Only):** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Provide fast startup, deterministic exit codes, clean stdin/stdout/stderr separation, and `--json` output where applicable.
  - Stream large inputs incrementally without unbounded memory allocation.
  - Keep library logic (`src/lib.rs`) decoupled from CLI argument parsing (`src/main.rs`).
  - Test valid flags, invalid arguments, stdin/stdout pipes, and non-zero failure paths using AAA + FIRST.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- [ ] Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.
- [ ] Add `#![forbid(unsafe_code)]` to crate root (`src/lib.rs` / `src/main.rs`).

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.
