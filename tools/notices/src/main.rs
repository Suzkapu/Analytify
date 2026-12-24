use std::{env, fs, path::Path, process::ExitCode};

/// Writes the list to its place, or to the file named as the only argument.
fn main() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let target = env::args()
        .nth(1)
        .map_or(root.join(analytify_notices::FILE), Into::into);
    let written = analytify_notices::of_workspace(&root)
        .and_then(|list| fs::write(target, list).map_err(|e| e.to_string()));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
