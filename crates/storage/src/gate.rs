use crate::{Change, Engine, StoreError, Task, Turn};
use std::{cell::Cell, future::ready, rc::Rc};

/// Ends saving for everyone who still holds this handle, such as a request on its way while someone
/// signs out. The engine behind it stays open for the next one.
pub struct Gate {
    engine: Rc<dyn Engine>,
    open: Cell<bool>,
}

impl Gate {
    pub fn new(engine: Rc<dyn Engine>) -> Self {
        Self {
            engine,
            open: Cell::new(true),
        }
    }

    /// Whether changes go through from now on. Reading always works.
    pub fn set_open(&self, open: bool) {
        self.open.set(open);
    }
}

impl Engine for Gate {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        self.engine.read(keys)
    }
    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        self.engine.keys(prefix)
    }
    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        self.engine.scan(prefix)
    }
    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        if self.open.get() {
            self.engine.commit(changes)
        } else {
            Box::pin(ready(Err(StoreError::Blocked)))
        }
    }
    fn turn(&self) -> Task<'_, Turn> {
        self.engine.turn()
    }
    fn erase(&self) -> Task<'_, ()> {
        self.engine.erase()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        MemoryEngine,
        contract::{self, now},
    };

    #[test]
    fn a_gate_is_an_engine_until_it_closes() {
        let engine: Rc<dyn Engine> = Rc::<MemoryEngine>::default();
        let gate = Gate::new(engine.clone());
        now(contract::check(&gate)).unwrap();
        let before = now(engine.scan(String::new())).unwrap();
        let put = || vec![Change::Put("late".into(), "x".into())];
        gate.set_open(false);
        assert_eq!(now(gate.commit(put())), Err(StoreError::Blocked));
        assert_eq!(now(gate.scan(String::new())).unwrap(), before);
        // A new handle on the same engine is not affected.
        now(Gate::new(engine.clone()).commit(put())).unwrap();
        gate.set_open(true);
        now(gate.commit(vec![Change::Remove("late".into())])).unwrap();
        assert_eq!(now(engine.scan(String::new())).unwrap(), before);
    }

    /// Knows whether it was asked to clean up.
    #[derive(Default)]
    struct Cleaned(MemoryEngine, Cell<bool>);
    impl Engine for Cleaned {
        fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
            self.0.read(keys)
        }
        fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
            self.0.keys(prefix)
        }
        fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
            self.0.scan(prefix)
        }
        fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
            self.0.commit(changes)
        }
        fn erase(&self) -> Task<'_, ()> {
            self.1.set(true);
            Box::pin(ready(Err(StoreError::Blocked)))
        }
    }

    #[test]
    fn a_clean_up_reaches_the_engine() {
        let engine = Rc::<Cleaned>::default();
        let gate = Gate::new(engine.clone());
        assert_eq!(now(gate.erase()), Err(StoreError::Blocked));
        assert!(engine.1.get());
    }
}
