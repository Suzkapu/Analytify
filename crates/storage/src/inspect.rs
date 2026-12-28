use crate::{Archive, Engine, StoreError, library::read_as, record};
use serde_json::Value;
use std::collections::BTreeMap;

/// What a check found. Only counts, so that they may stand in a log.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Held {
    pub accounts: usize,
    pub rankings: usize,
    pub plays: usize,
}

/// Reads everything of all accounts once, the way an import would, and stops at the first record
/// that nobody could use any more. It changes nothing, so a backup can be tried with it.
pub async fn inspect(engine: &dyn Engine) -> Result<Held, StoreError> {
    let mut accounts: BTreeMap<String, Archive> = BTreeMap::new();
    for (key, text) in engine.scan(String::new()).await? {
        let parts = key.splitn(3, '/').collect::<Vec<_>>();
        let [source, id, own] = parts[..] else {
            read_as::<Value>(&key, &text)?;
            continue;
        };
        if record::source_from(source).is_none() {
            read_as::<Value>(&key, &text)?;
            continue;
        }
        let archive = accounts
            .entry(format!("{source}/{id}"))
            .or_insert_with(|| Archive::new(source, id));
        match own.split('/').next() {
            Some("ranking") => archive.rankings.push(read_as(&key, &text)?),
            Some("play") => archive.plays.push(read_as(&key, &text)?),
            Some("coverage") => archive.coverage.push(read_as(&key, &text)?),
            Some("item") => archive.items.push(read_as(&key, &text)?),
            Some("deleted") => archive.deleted.push(read_as(&key, &text)?),
            _ => drop(read_as::<Value>(&key, &text)?),
        }
    }
    let mut held = Held::default();
    for archive in accounts.values() {
        archive.check()?;
        held.accounts += 1;
        held.rankings += archive.rankings.len();
        held.plays += archive.plays.len();
    }
    Ok(held)
}
