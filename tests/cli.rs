use std::process::Command;

const PO: &str = "msgid \"\"\nmsgstr \"\"\n\"P: x\\n\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n\"Language: de\\n\"\n\nmsgid \"hello\"\nmsgstr \"hallo\"\n";

#[test]
fn compiles_po_to_mo() {
    let dir = tempfile::tempdir().unwrap();
    let po = dir.path().join("t.po");
    let mo = dir.path().join("out.mo");
    std::fs::write(&po, PO).unwrap();
    let st = Command::new(env!("CARGO_BIN_EXE_msgfmt"))
        .args(["-o"])
        .arg(&mo)
        .arg(&po)
        .status()
        .unwrap();
    assert!(st.success());
    let bytes = std::fs::read(&mo).unwrap();
    assert_eq!(&bytes[..4], &[0xde, 0x12, 0x04, 0x95]);
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 2);
}

#[test]
fn defaults_to_messages_mo() {
    let dir = tempfile::tempdir().unwrap();
    let po = dir.path().join("t.po");
    std::fs::write(&po, PO).unwrap();
    let st = Command::new(env!("CARGO_BIN_EXE_msgfmt"))
        .current_dir(dir.path())
        .arg(&po)
        .status()
        .unwrap();
    assert!(st.success());
    assert!(dir.path().join("messages.mo").exists());
}

#[test]
fn stdin_dash_writes_stdout() {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_msgfmt"))
        .args(["-o", "-", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(PO.as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(&out.stdout[..4], &[0xde, 0x12, 0x04, 0x95]);
}

#[test]
fn duplicate_msgid_fails() {
    let dir = tempfile::tempdir().unwrap();
    let po = dir.path().join("t.po");
    std::fs::write(
        &po,
        "msgid \"a\"\nmsgstr \"1\"\n\nmsgid \"a\"\nmsgstr \"2\"\n",
    )
    .unwrap();
    let st = Command::new(env!("CARGO_BIN_EXE_msgfmt"))
        .args(["-o"])
        .arg(dir.path().join("o.mo"))
        .arg(&po)
        .status()
        .unwrap();
    assert!(!st.success());
}
