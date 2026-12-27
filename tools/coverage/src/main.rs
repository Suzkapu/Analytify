use analytify_coverage::{FILE, Gaps, lines, problems, run, table};
use std::{env, fs, path::Path, process::ExitCode};

/// Compares with the list, or writes it anew with `--renew`.
fn check() -> Result<Vec<String>, String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let gaps = fs::read_to_string(root.join(FILE)).map_err(|e| format!("{FILE}: {e}"))?;
    let gaps = Gaps::read(&gaps)?;
    let files = run::files(&root)?;
    let lines = lines(&run::lcov(&root)?, &root.to_string_lossy(), &files);
    println!("{}", table(&lines));
    if env::args().any(|word| word == "--renew") {
        fs::write(root.join(FILE), gaps.renewed(&lines)).map_err(|e| e.to_string())?;
        return Ok(Vec::new());
    }
    Ok(problems(&lines, &files, &gaps))
}

fn main() -> ExitCode {
    let found = check().unwrap_or_else(|problem| vec![problem]);
    found.iter().for_each(|problem| eprintln!("{problem}"));
    match found.is_empty() {
        true => ExitCode::SUCCESS,
        false => ExitCode::FAILURE,
    }
}
