//! Tests of the `cuminc` command, including every file in `examples/`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn cuminc(args: &[&str], envs: &[(String, String)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cuminc"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env_clear()
        .envs(envs.iter().cloned())
        .args(args)
        .output()
        .unwrap()
}

/// `examples/X.<ext>` files, with the environment variables written in `examples/X.env`.
fn examples(ext: &str) -> Vec<(PathBuf, Vec<(String, String)>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples");
    let mut found = vec![];
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|e| e == ext) {
            let envs = fs::read_to_string(path.with_extension("env"))
                .unwrap_or_default()
                .lines()
                .filter_map(|line| {
                    let mut kv = line.splitn(2, '=');
                    Some((kv.next()?.to_string(), kv.next()?.to_string()))
                })
                .collect();
            found.push((path, envs));
        }
    }
    assert!(!found.is_empty());
    found
}

fn assert_clean_failure(name: &str, output: &Output) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{} should fail", name);
    assert!(!stderr.contains("panicked"), "{}: {}", name, stderr);
}

#[test]
fn examples_compile_to_expected_json() {
    for (path, envs) in examples("json") {
        let output = cuminc(&[path.with_extension("cumin").to_str().unwrap()], &envs);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{:?}: {}", path, stderr);
        let actual: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
        let expected: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(actual, expected, "{:?}", path);
    }
}

#[test]
fn invalid_examples_fail() {
    for (path, envs) in examples("fail") {
        let output = cuminc(&[path.with_extension("cumin").to_str().unwrap()], &envs);
        assert_clean_failure(path.to_str().unwrap(), &output);
    }
}

#[test]
fn yaml_output() {
    let output = cuminc(&["-T", "yaml", "examples/block.cumin"], &[]);
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains('7'));
}

#[test]
fn invalid_arguments_fail() {
    let missing = cuminc(&["examples/no_such_file.cumin"], &[]);
    assert_clean_failure("missing input", &missing);
    let format = cuminc(&["-T", "toml", "examples/block.cumin"], &[]);
    assert_clean_failure("unknown format", &format);
}
