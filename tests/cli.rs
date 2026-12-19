use std::fs;
use std::process::Command;

#[test]
fn crc32_output_for_known_bytes() {
    let dir = std::env::temp_dir().join(format!("crcsum-cli-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.bin");
    fs::write(&file, b"123456789").unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_crc"))
        .arg(&file)
        .arg("--algo")
        .arg("crc32")
        .output()
        .unwrap();

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("crc32"));
    assert!(stdout.contains("cbf43926"));
    assert!(stdout.contains("sample.bin"));

    fs::remove_dir_all(&dir).unwrap();
}
