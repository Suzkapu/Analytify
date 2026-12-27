//! Runs the tests with the counters of the compiler and reads them.

use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Files whose lines count. Tests and what builds the app don't.
pub fn counts(file: &str) -> bool {
    file.ends_with(".rs")
        && file.contains("/src/")
        && !file.contains("/tests/")
        && !file.ends_with("/tests.rs")
}

/// The programs in the answer of `cargo test --no-run --message-format=json`.
pub fn programs(answer: &str) -> Vec<String> {
    let messages = answer.lines().filter_map(|l| serde_json::from_str(l).ok());
    messages
        .filter_map(|message: Value| message["executable"].as_str().map(String::from))
        .collect()
}

fn output(command: &mut Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let done = command.stderr(Stdio::inherit()).output();
    let done = done.map_err(|e| format!("{name}: {e}"))?;
    match done.status.success() {
        true => String::from_utf8(done.stdout).map_err(|e| format!("{name}: {e}")),
        false => Err(format!("{name} failed, see above.")),
    }
}

/// Every file that counts, with its text.
pub fn files(root: &Path) -> Result<BTreeMap<String, String>, String> {
    let list = output(Command::new("git").arg("ls-files").current_dir(root))?;
    let ours = list.lines().filter(|file| counts(file));
    ours.map(|file| {
        let text = fs::read_to_string(root.join(file));
        Ok((file.to_string(), text.map_err(|e| format!("{file}: {e}"))?))
    })
    .collect()
}

fn tools() -> Result<PathBuf, String> {
    let rust = output(Command::new("rustc").args(["--print", "sysroot"]))?;
    let version = output(Command::new("rustc").arg("-vV"))?;
    let host = version.lines().find_map(|line| line.strip_prefix("host: "));
    let folder = Path::new(rust.trim()).join("lib/rustlib");
    let folder = folder.join(host.unwrap_or_default()).join("bin");
    match folder.join("llvm-cov").exists() {
        true => Ok(folder),
        false => Err("Run “rustup component add llvm-tools” first.".into()),
    }
}

/// Runs all tests and returns what `llvm-cov` counted.
pub fn lcov(root: &Path) -> Result<String, String> {
    let tools = tools()?;
    let target = root.join("target/coverage");
    let counted = target.join("counted");
    // Numbers of an earlier run belong to other programs.
    if counted.exists() {
        fs::remove_dir_all(&counted).map_err(|e| e.to_string())?;
    }
    let cargo = |more: &[&str]| {
        let mut cargo = Command::new("cargo");
        cargo.args([
            "test",
            "--workspace",
            "--locked",
            "--lib",
            "--bins",
            "--tests",
        ]);
        cargo.args(more).current_dir(root);
        cargo.env("RUSTFLAGS", "-Cinstrument-coverage");
        cargo.env("LLVM_PROFILE_FILE", counted.join("%m-%p.profraw"));
        cargo.env("CARGO_TARGET_DIR", &target);
        cargo
    };
    let programs = programs(&output(&mut cargo(&["--no-run", "--message-format=json"]))?);
    let passed = cargo(&[]).status().map_err(|e| e.to_string())?;
    if !passed.success() {
        return Err("A test failed.".into());
    }
    let sum = counted.join("sum.profdata");
    let raw = fs::read_dir(&counted).map_err(|e| e.to_string())?;
    let raw = raw.filter_map(|file| Some(file.ok()?.path()));
    let mut merge = Command::new(tools.join("llvm-profdata"));
    merge.args(["merge", "-sparse", "-o"]).arg(&sum).args(raw);
    output(&mut merge)?;
    let mut export = Command::new(tools.join("llvm-cov"));
    export.args(["export", "--format=lcov", "-instr-profile"]);
    export.arg(&sum);
    export.args(programs.iter().flat_map(|program| ["--object", program]));
    output(&mut export)
}
