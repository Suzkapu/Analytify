//! IndexedDB, the database that every browser brings along.

use crate::{Change, Engine, StoreError, Task};
use js_sys::Promise;
use std::cell::RefCell;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    IdbDatabase, IdbKeyRange, IdbObjectStore, IdbOpenDbRequest, IdbRequest, IdbTransaction,
    IdbTransactionMode,
};

/// The version of the empty database. What is saved in it has its own format in `Library`.
const VERSION: u32 = 1;
const RECORDS: &str = "records";

/// One database of this website. Several tabs can use it at once.
pub struct BrowserEngine {
    name: String,
    /// Browsers may close it at any time, for example after the computer was asleep.
    open: RefCell<Option<IdbDatabase>>,
}

fn blocked(_: JsValue) -> StoreError {
    StoreError::Blocked
}

/// Waits until one of the two functions is called.
async fn wait(listen: impl FnOnce(&js_sys::Function, &js_sys::Function)) -> Result<(), StoreError> {
    let mut listen = Some(listen);
    let answer = Promise::new(&mut |done, failed| {
        if let Some(listen) = listen.take() {
            listen(&done, &failed);
        }
    });
    JsFuture::from(answer).await.map(|_| ()).map_err(blocked)
}

/// Answers are there and changes are saved once the transaction is complete. If one change fails, the
/// browser takes back all of them.
async fn complete(transaction: &IdbTransaction) -> Result<(), StoreError> {
    wait(|done, failed| {
        transaction.set_oncomplete(Some(done));
        transaction.set_onabort(Some(failed));
    })
    .await
}

/// Everything that starts with this text. No key contains the last character of Unicode's first
/// plane, because it never stands for a letter.
fn beginning(prefix: &str) -> Result<IdbKeyRange, StoreError> {
    let end = format!("{prefix}\u{ffff}");
    IdbKeyRange::bound(&prefix.into(), &end.into()).map_err(blocked)
}

fn texts(request: &IdbRequest) -> Result<Vec<Option<String>>, StoreError> {
    let list = js_sys::Array::from(&request.result().map_err(blocked)?);
    Ok(list.iter().map(|text| text.as_string()).collect())
}

fn text(key: &str, value: Option<String>) -> Result<String, StoreError> {
    value.ok_or_else(|| StoreError::Damaged(key.into()))
}

impl BrowserEngine {
    pub async fn open(name: &str) -> Result<Self, StoreError> {
        let engine = Self {
            name: name.into(),
            open: RefCell::new(None),
        };
        engine.connect().await?;
        Ok(engine)
    }

    /// Removes the whole database, also if it can't be opened any more.
    pub async fn delete(name: &str) -> Result<(), StoreError> {
        let window = web_sys::window().ok_or(StoreError::Blocked)?;
        let factory = window.indexed_db().map_err(blocked)?;
        let request = factory.ok_or(StoreError::Blocked)?.delete_database(name);
        let request = request.map_err(blocked)?;
        wait(|done, failed| {
            request.set_onsuccess(Some(done));
            request.set_onerror(Some(failed));
            // A tab that does not let go. The browser deletes it once that tab is closed.
            request.set_onblocked(Some(failed));
        })
        .await
    }

    async fn connect(&self) -> Result<IdbDatabase, StoreError> {
        let window = web_sys::window().ok_or(StoreError::Blocked)?;
        let factory = window.indexed_db().map_err(blocked)?;
        let factory = factory.ok_or(StoreError::Blocked)?;
        let request = factory.open_with_u32(&self.name, VERSION);
        let request: IdbOpenDbRequest = request.map_err(blocked)?;
        let new = request.clone();
        let create = Closure::once(move || {
            let database: Option<IdbDatabase> = new.result().ok().and_then(|r| r.dyn_into().ok());
            if let Some(database) = database {
                let _ = database.create_object_store(RECORDS);
            }
        });
        request.set_onupgradeneeded(Some(create.as_ref().unchecked_ref()));
        wait(|done, failed| {
            request.set_onsuccess(Some(done));
            request.set_onerror(Some(failed));
        })
        .await?;
        let database = request.result().map_err(blocked)?;
        let database: IdbDatabase = database.dyn_into().map_err(blocked)?;
        // Another tab wants to delete or renew the database and has to wait until everyone let go.
        let closing = database.clone();
        let close = Closure::<dyn FnMut()>::new(move || closing.close());
        database.set_onversionchange(Some(close.as_ref().unchecked_ref()));
        close.forget();
        *self.open.borrow_mut() = Some(database.clone());
        Ok(database)
    }

    async fn start(
        &self,
        mode: IdbTransactionMode,
    ) -> Result<(IdbTransaction, IdbObjectStore), StoreError> {
        let begin = |database: &IdbDatabase| {
            let transaction = database.transaction_with_str_and_mode(RECORDS, mode)?;
            let store = transaction.object_store(RECORDS)?;
            Ok::<_, JsValue>((transaction, store))
        };
        let open = self.open.borrow().clone();
        if let Some(Ok(started)) = open.as_ref().map(begin) {
            return Ok(started);
        }
        begin(&self.connect().await?).map_err(blocked)
    }
}

impl Engine for BrowserEngine {
    fn read(&self, keys: Vec<String>) -> Task<'_, Vec<Option<String>>> {
        Box::pin(async move {
            let (transaction, store) = self.start(IdbTransactionMode::Readonly).await?;
            let requests = keys.iter().map(|key| store.get(&key.as_str().into()));
            let requests: Vec<_> = requests.collect::<Result<_, _>>().map_err(blocked)?;
            if requests.is_empty() {
                return Ok(Vec::new());
            }
            complete(&transaction).await?;
            let answers = keys.iter().zip(requests).map(|(key, request)| {
                let value = request.result().map_err(blocked)?;
                let missing = value.is_undefined();
                (!missing).then(|| text(key, value.as_string())).transpose()
            });
            answers.collect()
        })
    }

    fn keys(&self, prefix: String) -> Task<'_, Vec<String>> {
        Box::pin(async move {
            let (transaction, store) = self.start(IdbTransactionMode::Readonly).await?;
            let range = beginning(&prefix)?;
            let keys = store.get_all_keys_with_key(&range).map_err(blocked)?;
            complete(&transaction).await?;
            let keys = texts(&keys)?.into_iter().map(|key| text(&prefix, key));
            let mut keys: Vec<_> = keys.collect::<Result<_, _>>()?;
            // The browser sorts some rare characters differently.
            keys.sort_unstable();
            Ok(keys)
        })
    }

    fn scan(&self, prefix: String) -> Task<'_, Vec<(String, String)>> {
        Box::pin(async move {
            let (transaction, store) = self.start(IdbTransactionMode::Readonly).await?;
            let range = beginning(&prefix)?;
            let keys = store.get_all_keys_with_key(&range).map_err(blocked)?;
            let values = store.get_all_with_key(&range).map_err(blocked)?;
            complete(&transaction).await?;
            let pairs = texts(&keys)?.into_iter().zip(texts(&values)?);
            let pairs = pairs.map(|(key, value)| {
                let key = text(&prefix, key)?;
                let value = text(&key, value)?;
                Ok((key, value))
            });
            let mut pairs: Vec<_> = pairs.collect::<Result<_, StoreError>>()?;
            pairs.sort_unstable();
            Ok(pairs)
        })
    }

    fn commit(&self, changes: Vec<Change>) -> Task<'_, ()> {
        Box::pin(async move {
            if changes.is_empty() {
                return Ok(());
            }
            let (transaction, store) = self.start(IdbTransactionMode::Readwrite).await?;
            for change in &changes {
                let request = match change {
                    Change::Put(key, value) => {
                        store.put_with_key(&value.as_str().into(), &key.as_str().into())
                    }
                    Change::Remove(key) => store.delete(&key.as_str().into()),
                };
                if request.is_err() {
                    let _ = transaction.abort();
                    return Err(StoreError::Blocked);
                }
            }
            complete(&transaction).await
        })
    }
}
