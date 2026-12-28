//! `analytify-server` answers requests and asks Spotify every hour. `import <file>` takes the export
//! of the previous Analytify, with `-` from the input. `check <file>` reads a copy of the data.
//!
//! Settings come from the environment, see docs/how-to/sync-server.md.

use analytify_server::{House, Office, Problem, Spotify, here, serve};
use analytify_storage::{FileEngine, StoreError};
use std::{env, fs, io, process::ExitCode, rc::Rc, time::Duration};

const DAY: Duration = Duration::from_secs(86_400);

fn setting(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn open() -> Result<Office, String> {
    open_file(setting("ANALYTIFY_DATA").ok_or("ANALYTIFY_DATA names no file")?)
}

fn open_file(file: String) -> Result<Office, String> {
    let spotify = Spotify::new(setting("ANALYTIFY_SPOTIFY").as_deref());
    let spotify = spotify.ok_or("ANALYTIFY_SPOTIFY is only for a stand-in on 127.0.0.1")?;
    let friends = match setting("ANALYTIFY_FRIENDS").as_deref() {
        None => false,
        Some("on") => true,
        Some(_) => return Err("ANALYTIFY_FRIENDS can only be on or empty".into()),
    };
    let office = Office::open(move || {
        let engine = Rc::new(FileEngine::open(file)?);
        let house = House::new(engine, Rc::new(spotify), Rc::new(here));
        Ok(house.with_friends(friends))
    });
    office.map_err(|error| format!("the data can't be opened, {}", reason(&error)))
}

/// Everyone can read the log of an import, so nothing in it may name an account.
fn reason(error: &StoreError) -> &'static str {
    match error {
        StoreError::Blocked => "it is in use or the disk refuses",
        StoreError::Damaged(_) => "it is damaged",
        StoreError::Newer => "a newer version wrote it",
        StoreError::OtherAccount => "it belongs to someone else",
    }
}

async fn import(file: &str) -> Result<(), String> {
    let text = match file {
        "-" => io::read_to_string(io::stdin()),
        file => fs::read_to_string(file),
    };
    let text = text.map_err(|error| format!("{file}: {error}"))?;
    let office = open()?;
    let found = office.ask(|house| async move { house.import(&text).await });
    let found = found.await.ok_or("the data is closed")?;
    let found = found.map_err(|problem| match problem {
        Problem::Unreadable => "Nothing was imported, the export can't be read",
        _ => "The import stopped early. What arrived stays, and doing it again is safe",
    })?;
    println!(
        "{} people, {} of them were never here, {} deleted their data here",
        found.people, found.waiting, found.refused
    );
    println!(
        "New: {} plays and {} lists. Already there: {}. Left out: {}",
        found.plays, found.rankings, found.already, found.skipped
    );
    Ok(())
}

/// Tries a backup. An empty or missing file would open as well, and so would one that was cut off in
/// its first line, but they help nobody.
async fn check(file: &str) -> Result<(), String> {
    if !fs::read(file).is_ok_and(|bytes| bytes.contains(&b'\n')) {
        return Err("There is nothing in this copy".into());
    }
    let office = open_file(file.into())?;
    let held = office.ask(|house| async move { house.check().await });
    let held = held.await.ok_or("the data is closed")?;
    let held = held.map_err(|error| format!("This copy is of no use, {}", reason(&error)))?;
    println!(
        "{} accounts, {} plays and {} lists can be read",
        held.accounts, held.plays, held.rankings
    );
    Ok(())
}

async fn run() -> Result<(), String> {
    let mut words = env::args().skip(1);
    match (words.next().as_deref(), words.next()) {
        (Some("import"), Some(file)) => import(&file).await,
        (Some("import"), None) => Err("analytify-server import <file>".into()),
        (Some("check"), Some(file)) => check(&file).await,
        (Some("check"), None) => Err("analytify-server check <file>".into()),
        (Some(other), _) => Err(format!("unknown command {other}")),
        (None, _) => {
            let office = open()?;
            let listen = setting("ANALYTIFY_LISTEN").unwrap_or("127.0.0.1:8091".into());
            let listener = tokio::net::TcpListener::bind(&listen).await;
            let listener = listener.map_err(|error| format!("{listen}: {error}"))?;
            let address = listener.local_addr().map_err(|error| error.to_string())?;
            eprintln!("Analytify listens on {address}");
            tokio::spawn(collect(office.clone()));
            tokio::spawn(tidy_daily(office.clone()));
            let ended = serve(listener, office).await;
            ended.map_err(|error| error.to_string())
        }
    }
}

async fn collect(office: Office) {
    loop {
        if !office.start_rounds().await {
            eprintln!("The data of the people could not be read");
        }
        // Whoever switches it on sees the first result soon.
        tokio::time::sleep(Duration::from_secs(2)).await;
    }
}

async fn tidy_daily(office: Office) {
    loop {
        let result = office.ask(|house| async move { house.tidy().await });
        if !matches!(result.await, Some(Ok(()))) {
            eprintln!("Old devices could not be cleared away");
        }
        tokio::time::sleep(DAY).await;
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}
