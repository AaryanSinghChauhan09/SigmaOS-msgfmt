# SigmaOS-msgfmt Component Wiki

msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21)

## Overview

SigmaOS-msgfmt is a SigmaOS component. **Kind:** library · **Category:** i18n

**Provides:** `msgfmt`, `sigmaos-msgfmt`

**Depends on:** (none)

**License:** GPL-3.0-or-later · **Maturity:** stable

**Test evidence:** cargo test: 10 unit + 4 CLI tests green; .mo output byte-identical vs msgfmt 0.21 across fixtures (hash sizes N=1..32, context/plural/fuzzy/escapes, multi-input merge); clippy -D warnings clean; fmt clean

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

Run the build/test/lint gates before committing:

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

See `AGENTS.md` and `COMPONENT.toml` for the full contract and agent rules.

## Roadmap

**Next milestone:** msgunfmt (.mo -> .po decompiler); msgcmp catalog comparison; -j jobs parallelism; --check-domain header validation

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation details are established from the component repository's source, CI, and release evidence.*
