use crate::{Change, Engine, Task};
use std::{cell::RefCell, collections::BTreeMap, future::ready};

/// Forgets everything at the end. For tests and for sample data.
#[derive(Default)]
pub struct MemoryEngine(RefCell<BTreeMap<String, String>>);

pub(crate) type Map = BTreeMap<String, String>;

pub(crate) fn scan(map: &Map, prefix: &str) -> Vec<(String, String)> {
    map.range(prefix.to_string()..)
        .take_while(|(key, _)| key.starts_with(prefix))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub(crate) fn keys(map: &Map, prefix: &str) -> Vec<String> {
    map.range(prefix.to_string()..)
        .map(|(key, _)| key)
        .take_while(|key| key.starts_with(prefix))
        .cloned()
        .collect()
}

pub(crate) fn read(map: &Map, keys: &[String]) -> Vec<Option<String>> {
    keys.iter().map(|key| map.get(key).cloned()).collect()
}

pub(crate) fn apply(map: &mut Map, changes: Vec<Change>) {
    for change in changes {
        match change {
            Change::Put(key, value) => map.insert(key, value),
            Change::Remove(key) => map.remove(&key),
        };
    }
}

impl Engine for MemoryEngine {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        Box::pin(ready(Ok(read(&self.0.borrow(), &keys))))
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        Box::pin(ready(Ok(keys(&self.0.borrow(), &prefix))))
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        Box::pin(ready(Ok(scan(&self.0.borrow(), &prefix))))
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        apply(&mut self.0.borrow_mut(), changes);
        Box::pin(ready(Ok(())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contract;

    #[test]
    fn memory_keeps_the_contract() {
        contract::now(contract::check(&MemoryEngine::default())).unwrap();
    }
}
