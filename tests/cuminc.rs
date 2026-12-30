//! Tests of the `cuminc` command, including every file in `examples/`.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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

/// Output of `cuminc args`, given `code` to stdin
fn compile_stdin(args: &[&str], code: &str) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_cuminc"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(code.as_bytes()).unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{:?}: {}", args, code);
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn reads_stdin() {
    assert_eq!(compile_stdin(&[], "[1, 2]"), "[1,2]\n");
    assert_eq!(compile_stdin(&["-"], "[1, 2]"), "[1,2]\n");
}

#[test]
fn output_types() {
    for args in [["-T", "json"], ["-T", "JSON"], ["--type", "Json"]] {
        assert_eq!(compile_stdin(&args, "{{ x = 1 }}"), "{\"x\":1}\n");
    }
    for args in [["-T", "yaml"], ["-T", "YAML"], ["--type", "Yaml"]] {
        assert!(compile_stdin(&args, "{{ x = 1 }}").contains("x: 1\n"));
    }
}

/// Strings which look like other types must be quoted, and so on.
#[test]
fn yaml_has_the_same_value_as_json() {
    let code = r#"{{
        numbers = [0, 1, 18446744073709551615],
        negative = -9223372036854775808,
        floats = [0.5, -1.25, 1000000.0, 0.000001],
        strings = ["", " a ", "1", "1.5", "true", "null", "~", "no", "- a", "a: b", "a # b", "{", "x\ny\n", "日本", "'", "\"", "\\"],
        empty = ([], None, Null, {{}}),
        nested = [[1, 2], [3]],
        dicts = [{{ a = 1, b = [true, false] }}],
        # = "sharp",
        @x = "at",
    }}"#;
    let yaml = compile_stdin(&["-T", "yaml"], code);
    let from_yaml: serde_json::Value = serde_saphyr::from_str(&yaml).unwrap();
    let from_json: serde_json::Value = serde_json::from_str(&compile_stdin(&[], code)).unwrap();
    assert_eq!(from_yaml, from_json, "{}", yaml);
}

#[test]
fn help_and_version() {
    let version = cuminc(&["--version"], &[]);
    assert!(version.status.success());
    let version = String::from_utf8(version.stdout).unwrap();
    assert!(version.contains(env!("CARGO_PKG_VERSION")), "{}", version);
    let help = cuminc(&["--help"], &[]);
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(
        help.contains("--type") && help.contains("INPUT"),
        "{}",
        help
    );
}

#[test]
fn invalid_arguments_fail() {
    let missing = cuminc(&["examples/no_such_file.cumin"], &[]);
    assert_clean_failure("missing input", &missing);
    let format = cuminc(&["-T", "toml", "examples/block.cumin"], &[]);
    assert_clean_failure("unknown format", &format);
    let option = cuminc(&["--no-such-option"], &[]);
    assert_clean_failure("unknown option", &option);
}
