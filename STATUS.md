# SigmaOS-msgfmt — Status, Connections & AI Agent Rules

> **Last Inspected:** 2026-12-17 · **License:** `GPL-3.0-or-later` · **Maturity:** `stable`

## 1. Current Working Status

- **Description:** msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21)
- **Category / Domain:** `i18n` (CLI Utilities, Coreutils, Developer Tools & Libraries)
- **Primary Language:** `Rust` · **Source Files:** 2 (881 non-empty LOC) · **Dedicated Test Files:** 1
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Pending

## 2. Connections

- **Provides:** `msgfmt`, `sigmaos-msgfmt`
- **Depends On:** None declared

## 3. AI Agent Rules & Competitor Parity

- Read `.agents/skills/sigmaos-msgfmt-maintenance/SKILL.md` before making changes.
- **Comparable Open-Source OS Benchmarks:** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- Follow SigmaOS engineering standards: no stubs, SigmaOS identity only, single `main` branch, zero hardcoded secrets, AAA + FIRST tests.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `stable`
- **Next milestone:** msgunfmt (.mo -> .po decompiler); msgcmp catalog comparison; -j jobs parallelism; --check-domain header validation
- **Test evidence:** cargo test: 10 unit + 4 CLI tests green; .mo output byte-identical vs msgfmt 0.21 across fixtures (hash sizes N=1..32, context/plural/fuzzy/escapes, multi-input merge); clippy -D warnings clean; fmt clean
- Declared next milestone: msgunfmt (.mo -> .po decompiler); msgcmp catalog comparison; -j jobs parallelism; --check-domain header validation
- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
