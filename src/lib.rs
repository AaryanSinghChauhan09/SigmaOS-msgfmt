#![forbid(unsafe_code)]
//! msgfmt(1)-compatible `.po` → `.mo` binary message catalog compiler.
//!
//! Parses textual PO files (comments, flags, `msgctxt`, `msgid`,
//! `msgid_plural`, `msgstr[n]`, obsolete `#~` entries) and emits the
//! GNU gettext binary catalog format:
//!
//! ```text
//! magic 0x950412de | revision 0 | N | orig_tab | trans_tab |
//! hash_size | hash_off | (len,off)×N msgids | (len,off)×N msgstrs |
//! hash_size×u32 | string section
//! ```
//!
//! Entries are sorted by their stored msgid bytes
//! (`ctx\x04id`, or `sing\0plur` for plurals). Fuzzy entries are
//! skipped unless `use_fuzzy`; entries with no non-empty translation
//! are skipped. Multiple input files merge into one catalog with
//! duplicate-definition errors, like real msgfmt.
//!
//! `--check` performs the observed subset of real checks: syntax
//! errors are fatal, plural entries require `plural=`/`nplurals=` in
//! the header, and missing recommended header fields produce
//! warnings.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One parsed PO entry.
#[derive(Debug, Clone, Default)]
pub struct PoEntry {
    /// `msgctxt` value, if present.
    pub context: Option<String>,
    /// `msgid` (singular form for plurals).
    pub id: String,
    /// `msgid_plural`, if present.
    pub id_plural: Option<String>,
    /// `(index, msgstr)` pairs — index 0 for plain entries.
    pub strs: Vec<(usize, String)>,
    /// `#, fuzzy` flag.
    pub fuzzy: bool,
    /// 1-based line where the entry started (for diagnostics).
    pub line: usize,
}

impl PoEntry {
    /// Stored msgid bytes: `ctx\x04id` or `sing\0plur` for plurals.
    pub fn key(&self) -> Vec<u8> {
        let mut k = Vec::new();
        if let Some(c) = &self.context {
            k.extend_from_slice(c.as_bytes());
            k.push(0x04);
        }
        k.extend_from_slice(self.id.as_bytes());
        if let Some(p) = &self.id_plural {
            k.push(0);
            k.extend_from_slice(p.as_bytes());
        }
        k
    }

    /// Stored msgstr bytes: plural forms joined with `\0`.
    pub fn value(&self) -> Vec<u8> {
        let mut v = Vec::new();
        let mut idx: Vec<&(usize, String)> = self.strs.iter().collect();
        idx.sort_by_key(|(i, _)| *i);
        for (n, (i, s)) in idx.iter().enumerate() {
            if n > 0 {
                v.push(0);
            }
            let _ = i;
            v.extend_from_slice(s.as_bytes());
        }
        v
    }

    /// True when every translation is empty (untranslated).
    pub fn untranslated(&self) -> bool {
        self.strs.iter().all(|(_, s)| s.is_empty())
    }
}

/// Diagnostics produced while compiling.
#[derive(Debug, Default)]
pub struct Report {
    /// `(line, message)` fatal errors.
    pub errors: Vec<(usize, String)>,
    /// `(line, message)` warnings.
    pub warnings: Vec<(usize, String)>,
    pub translated: usize,
    pub fuzzy: usize,
    pub untranslated: usize,
}

impl Report {
    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }
    /// Real msgfmt statistics line.
    pub fn statistics(&self) -> String {
        let mut s = String::new();
        let _ = writeln!(
            s,
            "{} translated messages, {} fuzzy translation{}, {} untranslated message{}.",
            self.translated,
            self.fuzzy,
            if self.fuzzy == 1 { "" } else { "s" },
            self.untranslated,
            if self.untranslated == 1 { "" } else { "s" },
        );
        s
    }
}

/// Parse one `.po` file's text into entries plus the raw header
/// entry (id == ""). Obsolete `#~` blocks are skipped.
pub fn parse_po(text: &str) -> (Vec<PoEntry>, Vec<(usize, String)>) {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    // `#, fuzzy` flag comments precede the entry they mark.
    let mut pending_fuzzy = false;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        if t.is_empty() {
            i += 1;
            continue;
        }
        if t.starts_with('#') {
            if t.starts_with("#,") && t.contains("fuzzy") {
                pending_fuzzy = true;
            }
            i += 1;
            continue;
        }
        // start of an entry at line i (1-based)
        let start_line = i + 1;
        let mut cur = PoEntry {
            line: start_line,
            ..Default::default()
        };
        let mut fuzzy = false;
        let mut seen_msgstr = false;
        // consume the entry: keyword lines + string continuations
        while i < lines.len() {
            let l = lines[i];
            let lt = l.trim();
            if lt.is_empty() {
                break;
            }
            if lt.starts_with('#') {
                // flag comments may appear between keyword lines
                if lt.starts_with("#,") && lt.contains("fuzzy") {
                    fuzzy = true;
                }
                i += 1;
                continue;
            }
            if lt.starts_with("#~") {
                // obsolete entry: skip to blank line
                while i < lines.len() && !lines[i].trim().is_empty() {
                    i += 1;
                }
                break;
            }
            // keyword or bare string continuation
            if let Some((kw, rest)) = split_keyword(lt) {
                // A new msgid/msgctxt after a completed msgstr starts
                // a new entry even without a separating blank line.
                if seen_msgstr && matches!(kw.as_str(), "msgid" | "msgctxt") && !cur.id.is_empty() {
                    cur.fuzzy = fuzzy;
                    entries.push(std::mem::take(&mut cur));
                    cur.line = i + 1;
                    cur.fuzzy = pending_fuzzy;
                    pending_fuzzy = false;
                    fuzzy = false;
                    seen_msgstr = false;
                }
                let kw_base = kw.split('[').next().unwrap_or(&kw).to_string();
                match kw_base.as_str() {
                    "msgctxt" => match parse_strings(rest, &lines, &mut i) {
                        Ok(v) => cur.context = Some(v),
                        Err(e) => errors.push((i + 1, e)),
                    },
                    "msgid" => match parse_strings(rest, &lines, &mut i) {
                        Ok(v) => cur.id = v,
                        Err(e) => errors.push((i + 1, e)),
                    },
                    "msgid_plural" => match parse_strings(rest, &lines, &mut i) {
                        Ok(v) => cur.id_plural = Some(v),
                        Err(e) => errors.push((i + 1, e)),
                    },
                    "msgstr" => {
                        seen_msgstr = true;
                        let idx = kw_bracket_index(&kw);
                        match parse_strings(rest, &lines, &mut i) {
                            Ok(v) => cur.strs.push((idx, v)),
                            Err(e) => errors.push((i + 1, e)),
                        }
                    }
                    _ => {
                        // unknown keyword — skip line (real msgfmt warns)
                        errors.push((i + 1, format!("unknown keyword '{kw}'")));
                        i += 1;
                    }
                }
            } else if lt.starts_with('"') {
                // continuation string belonging to previous keyword —
                // handled inside parse_strings; a stray one is an error
                errors.push((i + 1, "misplaced string".to_string()));
                i += 1;
            } else {
                errors.push((
                    i + 1,
                    format!("syntax error near '{}'", &lt[..lt.len().min(20)]),
                ));
                i += 1;
            }
        }
        cur.fuzzy = fuzzy || pending_fuzzy;
        pending_fuzzy = false;
        if !cur.id.is_empty() || cur.context.is_some() || !cur.strs.is_empty() {
            entries.push(cur);
        }
        // skip blank lines before next entry
        while i < lines.len() && lines[i].trim().is_empty() {
            i += 1;
        }
    }
    (entries, errors)
}

/// Split `msgid "..."` / `msgstr[3] "..."` style keyword prefix.
/// Returns `(keyword-with-brackets, rest-after-keyword)`.
fn split_keyword(lt: &str) -> Option<(String, &str)> {
    let sp = lt.find(char::is_whitespace)?;
    let (head, rest) = lt.split_at(sp);
    let kw = head.to_string();
    if matches!(
        kw.as_str(),
        "msgid" | "msgstr" | "msgctxt" | "msgid_plural" | "msgstr[0]"
    ) || kw.starts_with("msgstr[") && kw.ends_with(']')
    {
        Some((kw, rest.trim_start()))
    } else {
        None
    }
}

/// Extract the `[N]` index from a `msgstr[N]` head.
fn kw_bracket_index(head: &str) -> usize {
    head.strip_prefix("msgstr[")
        .and_then(|s| s.strip_suffix(']'))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

/// Parse a (possibly multi-line) C-style string literal starting at
/// `rest` on the current line; consumes continuation `"..."` lines.
fn parse_strings<'a>(rest: &str, lines: &'a [&'a str], i: &mut usize) -> Result<String, String> {
    let mut out = String::new();
    let mut first = true;
    loop {
        let src = if first { rest } else { lines[*i].trim() };
        first = false;
        let src = src.trim_start();
        if !src.starts_with('"') {
            return Err("expected string literal".to_string());
        }
        let lit = parse_c_string(src)?;
        out.push_str(&lit.0);
        *i += 1;
        // continuation: next non-empty line starting with '"'
        let mut j = *i;
        while j < lines.len() && lines[j].trim().is_empty() {
            j += 1;
        }
        if j < lines.len() && lines[j].trim_start().starts_with('"') {
            *i = j;
            continue;
        }
        break;
    }
    Ok(out)
}

/// Parse one `"..."` C string literal at the start of `src`.
/// Returns `(value, bytes_consumed)`.
fn parse_c_string(src: &str) -> Result<(String, usize), String> {
    let b = src.as_bytes();
    if b.first() != Some(&b'"') {
        return Err("expected '\"'".to_string());
    }
    let mut out = String::new();
    let mut i = 1;
    while i < b.len() {
        match b[i] {
            b'"' => return Ok((out, i + 1)),
            b'\\' => {
                i += 1;
                if i >= b.len() {
                    return Err("trailing backslash".to_string());
                }
                match b[i] {
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    b'r' => out.push('\r'),
                    b'b' => out.push('\u{8}'),
                    b'f' => out.push('\u{c}'),
                    b'v' => out.push('\u{b}'),
                    b'a' => out.push('\u{7}'),
                    b'\\' => out.push('\\'),
                    b'"' => out.push('"'),
                    b'\'' => out.push('\''),
                    b'0'..=b'7' => {
                        // up to 3 octal digits
                        let mut val: u32 = 0;
                        let mut n = 0;
                        while n < 3 && i < b.len() && (b'0'..=b'7').contains(&b[i]) {
                            val = val * 8 + (b[i] - b'0') as u32;
                            i += 1;
                            n += 1;
                        }
                        i -= 1;
                        out.push(char::from_u32(val).unwrap_or('\u{fffd}'));
                    }
                    b'x' => {
                        i += 1;
                        let mut val: u32 = 0;
                        let mut n = 0;
                        while n < 2 && i < b.len() && b[i].is_ascii_hexdigit() {
                            val = val * 16 + (b[i] as char).to_digit(16).unwrap_or(0);
                            i += 1;
                            n += 1;
                        }
                        i -= 1;
                        out.push(char::from_u32(val).unwrap_or('\u{fffd}'));
                    }
                    other => {
                        out.push(other as char);
                    }
                }
                i += 1;
            }
            c if c < 0x80 => {
                out.push(c as char);
                i += 1;
            }
            _ => {
                // UTF-8 multibyte: copy the full char
                let ch = src[i..].chars().next().unwrap_or('\u{fffd}');
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    Err("unterminated string".to_string())
}

/// Options controlling compilation.
#[derive(Debug, Clone, Copy)]
pub struct MoOpts {
    /// Include `#, fuzzy` entries.
    pub use_fuzzy: bool,
    /// Emit the gettext hash table (real msgfmt default: on).
    pub hash: bool,
    /// String alignment in bytes (real default 1).
    pub alignment: usize,
}

impl Default for MoOpts {
    fn default() -> Self {
        Self {
            use_fuzzy: false,
            hash: true,
            alignment: 1,
        }
    }
}

/// Compile parsed entries into `.mo` bytes. Returns the catalog and
/// a filled report. Entries with parse errors already collected are
/// reported via `parse_po`; this function adds semantic checks.
pub fn compile(entries: &[PoEntry], opts: &MoOpts) -> (Vec<u8>, Report) {
    let mut report = Report::default();
    let mut items: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
    let mut seen: BTreeMap<Vec<u8>, usize> = BTreeMap::new();

    for e in entries {
        if e.fuzzy {
            report.fuzzy += 1;
            if !opts.use_fuzzy {
                continue;
            }
        }
        if e.untranslated() && !e.id.is_empty() {
            report.untranslated += 1;
            continue;
        }
        let key = e.key();
        if let Some(&prev) = seen.get(&key) {
            report.errors.push((
                e.line,
                format!(
                    "duplicate message definition...\n...this is the location of the first definition (line {})",
                    entries[prev].line
                ),
            ));
            continue;
        }
        seen.insert(key.clone(), items.len());
        items.push((key, e.value()));
        if !e.id.is_empty() {
            report.translated += 1;
        }
    }
    items.sort_by(|a, b| a.0.cmp(&b.0));

    if report.has_errors() {
        return (Vec::new(), report);
    }
    (emit_mo(&items, opts), report)
}

/// Semantic header checks mirroring observed `msgfmt -c` behaviour.
pub fn check_header(entries: &[PoEntry]) -> Report {
    let mut report = Report::default();
    let header = entries.iter().find(|e| e.id.is_empty());
    let has_plural_entries = entries.iter().any(|e| e.id_plural.is_some());
    if let Some(h) = header {
        let text = h.value();
        let text = String::from_utf8_lossy(&text);
        let get = |k: &str| -> Option<String> {
            text.lines().find_map(|l| {
                l.strip_prefix(k)
                    .and_then(|r| r.strip_prefix(':'))
                    .map(|v| v.trim().to_string())
            })
        };
        if has_plural_entries {
            if get("plural").is_none() {
                report.errors.push((
                    h.line,
                    "message catalog has plural form translations...\nbut header entry lacks a \"plural=EXPRESSION\" attribute".to_string(),
                ));
            }
            if get("nplurals").is_none() {
                report.errors.push((
                    h.line,
                    "message catalog has plural form translations...\nbut header entry lacks a \"nplurals=INTEGER\" attribute".to_string(),
                ));
            }
        }
        for field in [
            "PO-Revision-Date",
            "Last-Translator",
            "Language-Team",
            "MIME-Version",
            "Content-Transfer-Encoding",
            "Language",
        ] {
            if get(field).is_none() {
                report
                    .warnings
                    .push((h.line, format!("header field '{field}' missing in header")));
            }
        }
    } else if has_plural_entries {
        report.errors.push((
            0,
            "message catalog has plural form translations...\nbut there is no header entry"
                .to_string(),
        ));
    }
    report
}

/// Gettext `.mo` hash-table size: `next_prime((n * 4) / 3)`, clamped
/// to at least 3. `next_prime` follows gnulib semantics (`candidate |= 1`,
/// trial division treating 1 as prime); real msgfmt output shows the
/// prime 3 itself is skipped, so `next_prime(2) == 5`.
fn hash_size_for(n: usize) -> usize {
    let arg = (n * 4) / 3;
    let mut c = arg | 1;
    while c != 1 && (c == 3 || !is_prime(c)) {
        c += 2;
    }
    if c <= 2 {
        c = 3;
    }
    c
}

fn is_prime(n: usize) -> bool {
    if n <= 1 {
        return true; // gnulib is_prime treats 1 as prime
    }
    if n % 2 == 0 {
        return n == 2;
    }
    let mut d = 3;
    while d * d <= n {
        if n % d == 0 {
            return false;
        }
        d += 2;
    }
    true
}

/// Gettext `.mo` string hash: PJW (hashpjw) over the key bytes up to
/// the first NUL — i.e. `msgctxt\x04msgid`, or just `msgid` for plural
/// entries. Table lookup uses double hashing: `idx = h % size`,
/// `incr = 1 + h % (size - 2)`; the table stores 1-based msgid indices
/// (0 = empty). Verified byte-identical against real msgfmt output.
fn mo_hash(key: &[u8]) -> u32 {
    let end = key.iter().position(|&b| b == 0).unwrap_or(key.len());
    let mut h: u32 = 0;
    for &b in &key[..end] {
        h = (h << 4).wrapping_add(b as u32);
        let g = h & 0xF000_0000;
        if g != 0 {
            h ^= g >> 24;
            h ^= g;
        }
    }
    h
}

/// Emit the `.mo` binary catalog.
fn emit_mo(items: &[(Vec<u8>, Vec<u8>)], opts: &MoOpts) -> Vec<u8> {
    let n = items.len();
    let hash_size = if opts.hash { hash_size_for(n) } else { 0 };
    let orig_off = 28usize;
    let trans_off = orig_off + 8 * n;
    let hash_off = trans_off + 8 * n;
    let str_off = hash_off + 4 * hash_size;

    // String section: all msgids first, then all msgstrs (gettext
    // layout), each NUL-terminated.
    let mut blob = Vec::new();
    let mut id_off = Vec::with_capacity(n);
    let mut val_off = Vec::with_capacity(n);
    for (k, _) in items {
        id_off.push((k.len(), str_off + blob.len()));
        blob.extend_from_slice(k);
        blob.push(0);
    }
    for (_, v) in items {
        val_off.push((v.len(), str_off + blob.len()));
        blob.extend_from_slice(v);
        blob.push(0);
    }

    let mut out = Vec::with_capacity(str_off + blob.len());
    out.extend_from_slice(&0x950412deu32.to_le_bytes()); // magic
    out.extend_from_slice(&0u32.to_le_bytes()); // revision
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(orig_off as u32).to_le_bytes());
    out.extend_from_slice(&(trans_off as u32).to_le_bytes());
    out.extend_from_slice(&(hash_size as u32).to_le_bytes());
    out.extend_from_slice(&(hash_off as u32).to_le_bytes());

    // orig_tab: (len, off) per msgid, in sorted item order
    for (kl, ko) in &id_off {
        out.extend_from_slice(&(*kl as u32).to_le_bytes());
        out.extend_from_slice(&(*ko as u32).to_le_bytes());
    }
    for (vl, vo) in &val_off {
        out.extend_from_slice(&(*vl as u32).to_le_bytes());
        out.extend_from_slice(&(*vo as u32).to_le_bytes());
    }

    // hash table: 1-based indices into the sorted item array
    if hash_size > 0 {
        let mut table = vec![0u32; hash_size];
        for (i, (k, _)) in items.iter().enumerate() {
            let h = mo_hash(k) as usize;
            let mut slot = h % hash_size;
            let incr = 1 + h % (hash_size - 2);
            while table[slot] != 0 {
                slot += incr;
                if slot >= hash_size {
                    slot -= hash_size;
                }
            }
            table[slot] = (i + 1) as u32;
        }
        for v in table {
            out.extend_from_slice(&v.to_le_bytes());
        }
    }

    // align string section
    while out.len() < str_off {
        out.push(0);
    }
    out.extend_from_slice(&blob);
    out
}

/// Merge entries parsed from several input texts, preserving order.
pub fn merge_parsed(texts: &[String]) -> (Vec<PoEntry>, Vec<(usize, String)>) {
    let mut all = Vec::new();
    let mut errors = Vec::new();
    for t in texts {
        let (e, er) = parse_po(t);
        all.extend(e);
        errors.extend(er);
    }
    (all, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(ctx: Option<&str>, id: &str, plural: Option<&str>, strs: &[&str]) -> PoEntry {
        PoEntry {
            context: ctx.map(String::from),
            id: id.to_string(),
            id_plural: plural.map(String::from),
            strs: strs
                .iter()
                .enumerate()
                .map(|(i, s)| (i, s.to_string()))
                .collect(),
            fuzzy: false,
            line: 1,
        }
    }

    #[test]
    fn parse_basic_and_context() {
        let text = "msgid \"\"\nmsgstr \"\"\n\"P: x\\n\"\n\nmsgctxt \"btn\"\nmsgid \"ok\"\nmsgstr \"OK\"\n";
        let (entries, errors) = parse_po(text);
        assert!(errors.is_empty());
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "");
        assert_eq!(entries[1].context.as_deref(), Some("btn"));
        assert_eq!(entries[1].key(), b"btn\x04ok".to_vec());
    }

    #[test]
    fn parse_plural_and_fuzzy() {
        let text = "#, fuzzy\nmsgid \"item\"\nmsgid_plural \"items\"\nmsgstr[0] \"a\"\nmsgstr[1] \"b\"\n\nmsgid \"x\"\nmsgstr \"\"\n";
        let (entries, _) = parse_po(text);
        assert!(entries[0].fuzzy);
        assert_eq!(entries[0].id_plural.as_deref(), Some("items"));
        assert_eq!(entries[0].value(), b"a\0b".to_vec());
        assert!(entries[1].untranslated());
    }

    #[test]
    fn parse_escapes_and_multiline() {
        let text = "msgid \"a\\n\\t\\\"q\\\"\"\n\" continued\"\nmsgstr \"b\\\\c\"\n";
        let (entries, errors) = parse_po(text);
        assert!(errors.is_empty());
        assert_eq!(entries[0].id, "a\n\t\"q\" continued");
        assert_eq!(entries[0].strs[0].1, "b\\c");
    }

    #[test]
    fn hash_size_matches_msgfmt() {
        // Empirical table from real msgfmt 0.21 (N = total entries incl. header).
        let cases = [
            (1usize, 3usize),
            (2, 5),
            (3, 5),
            (4, 5),
            (5, 7),
            (6, 11),
            (8, 11),
            (9, 13),
            (11, 17),
            (12, 17),
            (14, 19),
            (15, 23),
            (18, 29),
            (23, 31),
            (25, 37),
            (31, 41),
        ];
        for (n, want) in cases {
            assert_eq!(hash_size_for(n), want, "N={n}");
        }
    }

    #[test]
    fn pjw_hash_known_value() {
        // hashpjw("alpha") computed independently.
        assert_eq!(mo_hash(b"alpha"), 6_829_793);
        assert_eq!(mo_hash(b"item\0items"), mo_hash(b"item"));
    }

    #[test]
    fn compile_emits_sorted_mo_with_hash() {
        let entries = vec![
            entry(None, "", None, &["P: x\n"]),
            entry(None, "zeta", None, &["Z"]),
            entry(None, "alpha", None, &["A"]),
            entry(None, "beta", None, &["B"]),
        ];
        let (mo, report) = compile(&entries, &MoOpts::default());
        assert!(!report.has_errors());
        assert_eq!(&mo[..4], &[0xde, 0x12, 0x04, 0x95]);
        let n = u32::from_le_bytes(mo[8..12].try_into().unwrap()) as usize;
        assert_eq!(n, 4);
        let hash_size = u32::from_le_bytes(mo[20..24].try_into().unwrap()) as usize;
        assert_eq!(hash_size, 5); // next_prime(16/3=5) -> 5
                                  // msgids sorted: "", "alpha", "beta", "zeta"
        let orig_off = u32::from_le_bytes(mo[12..16].try_into().unwrap()) as usize;
        let str_off = 28 + 16 * n + 4 * hash_size;
        let first_len = u32::from_le_bytes(mo[orig_off..orig_off + 4].try_into().unwrap());
        let first_off = u32::from_le_bytes(mo[orig_off + 4..orig_off + 8].try_into().unwrap());
        assert_eq!(first_len, 0);
        assert_eq!(first_off as usize, str_off);
        // hash table nonzero entries point at valid 1-based indices
        let hash_off = u32::from_le_bytes(mo[24..28].try_into().unwrap()) as usize;
        let mut nonzero = 0;
        for i in 0..hash_size {
            let v = u32::from_le_bytes(
                mo[hash_off + 4 * i..hash_off + 4 * i + 4]
                    .try_into()
                    .unwrap(),
            );
            assert!(v == 0 || (1..=n as u32).contains(&v));
            nonzero += (v != 0) as usize;
        }
        assert_eq!(nonzero, n);
    }

    #[test]
    fn compile_skips_fuzzy_and_untranslated() {
        let mut f = entry(None, "fuz", None, &["F"]);
        f.fuzzy = true;
        let entries = vec![
            entry(None, "", None, &["P: x\n"]),
            f,
            entry(None, "todo", None, &[""]),
            entry(None, "ok", None, &["O"]),
        ];
        let (mo, report) = compile(&entries, &MoOpts::default());
        assert!(!report.has_errors());
        assert_eq!(report.fuzzy, 1);
        assert_eq!(report.untranslated, 1);
        let n = u32::from_le_bytes(mo[8..12].try_into().unwrap()) as usize;
        assert_eq!(n, 2); // header + "ok" only
                          // with --use-fuzzy the fuzzy entry is included
        let opts = MoOpts {
            use_fuzzy: true,
            ..MoOpts::default()
        };
        let (mo2, _) = compile(&entries, &opts);
        let n2 = u32::from_le_bytes(mo2[8..12].try_into().unwrap()) as usize;
        assert_eq!(n2, 3);
    }

    #[test]
    fn compile_no_hash_omits_table() {
        let entries = vec![
            entry(None, "", None, &["P: x\n"]),
            entry(None, "a", None, &["A"]),
        ];
        let opts = MoOpts {
            hash: false,
            ..MoOpts::default()
        };
        let (mo, _) = compile(&entries, &opts);
        assert_eq!(u32::from_le_bytes(mo[20..24].try_into().unwrap()), 0);
    }

    #[test]
    fn duplicate_msgid_is_error() {
        let entries = vec![
            entry(None, "", None, &["P: x\n"]),
            entry(None, "dup", None, &["1"]),
            entry(None, "dup", None, &["2"]),
        ];
        let (mo, report) = compile(&entries, &MoOpts::default());
        assert!(report.has_errors());
        assert!(mo.is_empty());
    }

    #[test]
    fn check_header_warns_on_missing_fields() {
        let entries = vec![
            entry(None, "", None, &["P: x\n"]),
            entry(None, "a", None, &["A"]),
        ];
        let report = check_header(&entries);
        assert!(report
            .warnings
            .iter()
            .any(|(_, m)| m.contains("MIME-Version")));
        assert!(report.warnings.iter().any(|(_, m)| m.contains("Language")));
    }
}
