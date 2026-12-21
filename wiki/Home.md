# SigmaOS-msgfmt

msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21)

## Overview

`SigmaOS-msgfmt` — msgfmt(1)-compatible .po to .mo binary message catalog compiler: msgctxt/msgid/msgid_plural/msgstr[N] parsing, fuzzy/untranslated filtering, PJW hash table with double hashing (byte-identical .mo vs msgfmt 0.21). It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
