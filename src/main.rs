#![forbid(unsafe_code)]
//! msgfmt — sigmaos-msgfmt CLI: .po → .mo compiler.

use sigmaos_msgfmt as m;
use std::io::Read;
use std::process::ExitCode;

const USAGE: &str = "\
msgfmt — generate binary message catalog from textual translation description

USAGE:
    msgfmt [OPTION]... FILE.po...

OPTIONS:
    -o, --output-file=FILE   write output to FILE ('-' = stdout)
    -f, --use-fuzzy          include fuzzy entries
    -c, --check              perform header/format checks
        --statistics         print translation statistics
    -h, --help               display this help and exit

All inputs are merged into one catalog.
With no -o the output is written to messages.mo.
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let mut out: Option<String> = None;
    let mut use_fuzzy = false;
    let mut check = false;
    let mut statistics = false;
    let mut inputs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        match a {
            "-o" | "--output-file" => {
                i += 1;
                out = args.get(i).cloned();
                if out.is_none() {
                    eprintln!("msgfmt: option '{a}' requires an argument");
                    return ExitCode::from(1);
                }
            }
            s if s.starts_with("--output-file=") => out = Some(s[14..].to_string()),
            "-f" | "--use-fuzzy" => use_fuzzy = true,
            "-c" | "--check" => check = true,
            "--statistics" => statistics = true,
            s if s.starts_with('-') && s != "-" => {
                eprintln!("msgfmt: invalid option -- '{s}'");
                eprintln!("Try 'msgfmt --help' for more information.");
                return ExitCode::from(1);
            }
            _ => inputs.push(a.to_string()),
        }
        i += 1;
    }
    if inputs.is_empty() {
        eprintln!("msgfmt: no input file given");
        return ExitCode::from(1);
    }

    // Read all inputs ("-" = stdin, once).
    let mut texts = Vec::new();
    for p in &inputs {
        let text = if p == "-" {
            let mut s = String::new();
            if std::io::stdin().read_to_string(&mut s).is_err() {
                eprintln!("msgfmt: failed to read stdin");
                return ExitCode::from(1);
            }
            s
        } else {
            match std::fs::read_to_string(p) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("msgfmt: {p}: {e}");
                    return ExitCode::from(1);
                }
            }
        };
        texts.push(text);
    }

    let (entries, perr) = m::merge_parsed(&texts);
    let opts = m::MoOpts {
        use_fuzzy,
        ..Default::default()
    };
    let (mo, mut report) = m::compile(&entries, &opts);
    for (line, msg) in perr {
        eprintln!("{line}:{msg}");
        report.errors.push((line, msg));
    }
    if check {
        let mut chk = m::check_header(&entries);
        for w in chk.warnings.drain(..) {
            eprintln!("warning: {}", w.1);
        }
        for e in chk.errors.drain(..) {
            eprintln!("error: {}", e.1);
        }
        if chk.has_errors() {
            report.errors.extend(chk.errors);
        }
    }
    if report.has_errors() {
        eprintln!(
            "msgfmt: found {} fatal error{}",
            report.errors.len(),
            if report.errors.len() == 1 { "" } else { "s" }
        );
        return ExitCode::FAILURE;
    }
    if statistics {
        print!("{}", report.statistics());
    }

    // All inputs merge into one catalog; without -o the output is
    // always `messages.mo` (real msgfmt behaviour, verified).
    let out_name = out.unwrap_or_else(|| "messages.mo".to_string());
    if out_name == "-" {
        use std::io::Write;
        let _ = std::io::stdout().write_all(&mo);
    } else if let Err(e) = std::fs::write(&out_name, &mo) {
        eprintln!("msgfmt: {out_name}: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
