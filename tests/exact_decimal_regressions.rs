use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn scratch_file(name: &str) -> PathBuf {
    std::env::temp_dir()
        .join(format!("shape-exact-decimal-{}", std::process::id()))
        .join(name)
}

fn run_shape(old: &PathBuf, new: &PathBuf, extra: &[&str]) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_shape"));
    command.arg(old).arg(new).args(extra).arg("--no-witness");
    command.output().expect("shape child should start")
}

#[test]
fn ordinary_human_output_matches_released_recorded_text() {
    let old = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/basic_old.csv");
    let new = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/basic_new.csv");
    let output = run_shape(&old, &new, &[]);
    assert_eq!(output.status.code(), Some(0), "stderr: {:?}", output.stderr);
    let old_text = old.to_string_lossy();
    let new_text = new.to_string_lossy();
    let normalized = String::from_utf8(output.stdout)
        .expect("human output should be UTF-8")
        .replace(old_text.as_ref(), "old.csv")
        .replace(new_text.as_ref(), "new.csv");
    let released = include_str!("fixtures/regression/released_shape_011_human.txt");
    assert_eq!(normalized, released);
}

#[test]
fn jsonl_decimal_keys_do_not_collapse_through_f64() {
    let old = scratch_file("old.jsonl");
    let new = scratch_file("new.jsonl");
    fs::create_dir_all(old.parent().expect("scratch parent"))
        .expect("scratch directory should be creatable");
    fs::write(
        &old,
        b"{\"loan_id\":9007199254740992.1,\"amount\":10.50}\n{\"loan_id\":9007199254740993,\"amount\":20.25}\n",
    )
    .expect("old JSONL should be writable");
    fs::write(
        &new,
        b"{\"loan_id\":9007199254740992.2,\"amount\":10.50}\n{\"loan_id\":9007199254740994,\"amount\":20.25}\n",
    )
    .expect("new JSONL should be writable");

    let output = run_shape(&old, &new, &["--key", "loan_id", "--json"]);
    assert_eq!(output.status.code(), Some(1), "stderr: {:?}", output.stderr);
    let report: Value = serde_json::from_slice(&output.stdout).expect("JSON report");
    assert_eq!(report["outcome"], "INCOMPATIBLE");
    assert_eq!(report["checks"]["row_granularity"]["key_overlap"], 0);
    assert_eq!(report["checks"]["key_viability"]["coverage"], 0.0);
}

#[test]
fn jsonl_capsule_preserves_exact_decimal_cell_text() {
    let old = scratch_file("capsule-old.jsonl");
    let new = scratch_file("capsule-new.jsonl");
    let capsule = scratch_file("exact-capsule");
    fs::create_dir_all(old.parent().expect("scratch parent"))
        .expect("scratch directory should be creatable");
    fs::write(
        &old,
        b"{\"loan_id\":9007199254740992.1,\"amount\":10.50}\n{\"loan_id\":9007199254740993,\"amount\":20.25}\n",
    )
    .expect("old JSONL should be writable");
    fs::write(
        &new,
        b"{\"loan_id\":9007199254740992.2,\"amount\":10.50}\n{\"loan_id\":9007199254740994,\"amount\":20.25}\n",
    )
    .expect("new JSONL should be writable");

    let output = run_shape(
        &old,
        &new,
        &[
            "--key",
            "loan_id",
            "--json",
            "--capsule-dir",
            capsule.to_str().expect("capsule path should be UTF-8"),
        ],
    );
    assert_eq!(output.status.code(), Some(1), "stderr: {:?}", output.stderr);
    assert_eq!(
        fs::read(capsule.join("inputs/old.csv")).expect("old capsule input"),
        b"loan_id,amount\n9007199254740992.1,10.5\n9007199254740993,20.25\n"
    );
    assert_eq!(
        fs::read(capsule.join("inputs/new.csv")).expect("new capsule input"),
        b"loan_id,amount\n9007199254740992.2,10.5\n9007199254740994,20.25\n"
    );
}

#[test]
fn finite_csv_exponents_are_numeric_without_binary_float_parsing() {
    let old = scratch_file("old.csv");
    let new = scratch_file("new.csv");
    fs::create_dir_all(old.parent().expect("scratch parent"))
        .expect("scratch directory should be creatable");
    fs::write(&old, b"loan_id,amount\nA,1e400\nB,2e-400\n").expect("old CSV should be writable");
    fs::write(&new, b"loan_id,amount\nA,1e400\nB,2e-400\n").expect("new CSV should be writable");

    let output = run_shape(&old, &new, &["--json"]);
    assert_eq!(output.status.code(), Some(0), "stderr: {:?}", output.stderr);
    let report: Value = serde_json::from_slice(&output.stdout).expect("JSON report");
    assert_eq!(report["outcome"], "COMPATIBLE");
    assert_eq!(report["checks"]["type_consistency"]["numeric_columns"], 1);
}
