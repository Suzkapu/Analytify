//! `analytify-song-league-server` answers requests, and with `link` it makes a link for the owner.
//!
//! Settings come from the environment, see docs/how-to/song-league-server.md.

use analytify_song_league_server::{House, Office, now, serve};
use analytify_storage::FileEngine;
use std::{env, process::ExitCode, rc::Rc, time::Duration};

const DAY: Duration = Duration::from_secs(86_400);

fn setting(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

async fn run() -> Result<(), String> {
    let file = setting("SONG_LEAGUE_DATA").ok_or("SONG_LEAGUE_DATA names no file")?;
    let office = Office::open(move || Ok(House::new(Rc::new(FileEngine::open(file)?))));
    let office = office.map_err(|error| format!("the data can't be opened: {error:?}"))?;
    match env::args().nth(1).as_deref() {
        Some("link") => {
            let address = setting("SONG_LEAGUE_ADDRESS").ok_or("SONG_LEAGUE_ADDRESS is empty")?;
            let link = office.link().await.ok_or("the data is closed")?;
            let link = link.map_err(|error| format!("no link: {error:?}"))?;
            // Browsers never send what follows the #, so it stands in no log.
            println!("{}/join#{}", address.trim_end_matches('/'), link.text);
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other}")),
        None => {
            let listen = setting("SONG_LEAGUE_LISTEN").unwrap_or("127.0.0.1:8090".into());
            let listener = tokio::net::TcpListener::bind(&listen).await;
            let listener = listener.map_err(|error| format!("{listen}: {error}"))?;
            let address = listener.local_addr().map_err(|error| error.to_string())?;
            tokio::spawn(tidy_daily(office.clone()));
            eprintln!("The Song League listens on {address}");
            let ended = serve(listener, office).await;
            ended.map_err(|error| error.to_string())
        }
    }
}

async fn tidy_daily(office: Office) {
    loop {
        let result = office.ask(|house| async move { house.tidy(now()).await });
        if !matches!(result.await, Some(Ok(()))) {
            eprintln!("Old data could not be cleared away");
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
