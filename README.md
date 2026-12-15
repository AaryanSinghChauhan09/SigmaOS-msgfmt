# SigmaOS-msgfmt

Category: i18n
Kind: library
Language: Rust

`msgfmt(1)`-compatible compiler from textual `.po` translation
descriptions to binary `.mo` message catalogs.

- Full `.po` syntax: `msgid`, `msgid_plural`, `msgstr[N]`, `msgctxt`
  (`\x04` separator), `#, fuzzy` flags, C-style string escapes,
  multi-line literals, obsolete `#~` blocks
- Catalog semantics: fuzzy entries skipped unless `--use-fuzzy`,
  untranslated entries omitted, duplicate-msgid fatal errors,
  entries sorted by stored key
- `.mo` binary format: magic `0x950412de`, header, orig/trans tables,
  string section, and the gettext hash table — PJW (hashpjw) hash over
  the key up to the first NUL, double hashing (`idx = h % size`,
  `incr = 1 + h % (size - 2)`), size `next_prime(n*4/3)` clamped to 3
- **Byte-identical output** vs GNU msgfmt 0.21, verified across
  catalog sizes, contexts, plurals, fuzzy entries and escapes
- CLI: `msgfmt [-o FILE] [-f] [-c] [--statistics] FILE.po...`;
  inputs merge into one catalog, default output `messages.mo`

## Library

`parse_po`, `compile`, `check_header`, `merge_parsed`, `PoEntry`,
`MoOpts`, `Report`.

## See Also

- SigmaOS-msgmerge — PO merger (planned sibling)
- SigmaOS-xgettext — source string extractor (planned sibling)
