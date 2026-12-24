use analytify_storage::Item;
use serde::Deserialize;

/// One line of `export.sql`.
#[derive(Deserialize)]
#[serde(tag = "row", rename_all = "kebab-case")]
pub enum Row {
    Account {
        account: String,
        /// The day that the old collector still works on.
        today: String,
    },
    /// The list of a day, without its time.
    Snapshot {
        account: String,
        list: String,
        range: String,
        day: String,
        entries: Vec<(u32, String)>,
    },
    /// A list with the time it was saved with.
    History {
        account: String,
        list: String,
        range: String,
        utc_ms: i64,
        offset: i16,
        entries: Vec<(u32, String)>,
    },
    Play {
        account: String,
        song: String,
        utc_ms: i64,
        offset: i16,
    },
    Item {
        item: Item,
    },
}
