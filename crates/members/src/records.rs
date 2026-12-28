//! How the records of this crate are saved.

use crate::Problem;
use analytify_storage::{Change, Engine, StoreError};
use serde::{Serialize, de::DeserializeOwned};

const LONGEST_NAME: usize = 40;

/// Letters, numbers and signs that everyone can see. Hidden ones could imitate another name.
pub(crate) fn clean_name(name: &str) -> Result<String, Problem> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let hidden = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let fits = (1..=LONGEST_NAME).contains(&name.chars().count());
    if fits && !name.contains(hidden) {
        Ok(name)
    } else {
        Err(Problem::BadName)
    }
}

pub(crate) fn put(prefix: &str, id: &str, record: &impl Serialize) -> Change {
    let text = serde_json::to_string(record).expect("records always become JSON");
    Change::Put(format!("{prefix}{id}"), text)
}

fn parse<T: DeserializeOwned>(key: &str, text: &str) -> Result<T, StoreError> {
    // The key contains no secret, only its mark.
    serde_json::from_str(text).map_err(|_| StoreError::Damaged(key.into()))
}

pub(crate) async fn get<T: DeserializeOwned>(
    engine: &dyn Engine,
    prefix: &str,
    id: &str,
) -> Result<Option<T>, StoreError> {
    let key = format!("{prefix}{id}");
    let text = engine.read(vec![key.clone()]).await?.remove(0);
    text.map(|text| parse(&key, &text)).transpose()
}

/// Everything of one kind with its ID or mark.
pub(crate) async fn all<T: DeserializeOwned>(
    engine: &dyn Engine,
    prefix: &str,
) -> Result<Vec<(String, T)>, StoreError> {
    let found = engine.scan(prefix.into()).await?.into_iter();
    found
        .map(|(key, text)| Ok((key[prefix.len()..].into(), parse(&key, &text)?)))
        .collect()
}
