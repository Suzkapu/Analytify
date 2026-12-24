//! `analytify-legacy old.jsonl` only counts. With a folder it also writes one archive per account.

use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    let mut arguments = env::args().skip(1);
    let Some(file) = arguments.next() else {
        eprintln!("Usage: analytify-legacy <export file> [folder for the archives]");
        return ExitCode::FAILURE;
    };
    match run(&file, arguments.next().as_deref()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("{why}");
            ExitCode::FAILURE
        }
    }
}

fn run(file: &str, folder: Option<&str>) -> Result<(), String> {
    let text = fs::read_to_string(file).map_err(|error| format!("Cannot read {file}: {error}"))?;
    let all = analytify_legacy::convert(&text).map_err(|p| format!("Nothing written: {p:?}"))?;
    for (index, (archive, report)) in all.iter().enumerate() {
        // Only numbers, so the output can be passed on.
        println!("Account {}: {report:#?}", index + 1);
        if let Some(folder) = folder {
            let path = Path::new(folder).join(format!("analytify-{}.json", index + 1));
            write_new(&path, &archive.to_text())
                .map_err(|error| format!("Cannot write {}: {error}", path.display()))?;
        }
    }
    Ok(())
}

/// Never replaces a file, and nobody else on this computer can read the new one.
fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    std::io::Write::write_all(&mut options.open(path)?, text.as_bytes())
}
