# AGENTS.md — SigmaOS-msgfmt

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Rules

- No unsafe code (`#![forbid(unsafe_code)]`).
- No hardcoded secrets — env vars or secret manager only.
- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.

## Component notes

- `.mo` layout: magic, revision 0, N, orig/trans table offsets,
  hash_size/hash_off, `(len,off)` pairs, string blob; len excludes NUL.
- Hash: PJW over key bytes up to first NUL (so plural entries hash
  only the singular msgid); double hashing; table stores 1-based
  sorted-item indices.
- `hash_size_for` replicates gnulib `next_prime((n*4)/3)` including
  the observed quirk that prime 3 is skipped (`next_prime(2) == 5`).
- Multiple input files merge into ONE catalog; default output is
  `messages.mo`, not per-file `.mo`.

## Repository Skill

- Read `.agents/skills/sigmaos-msgfmt-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
