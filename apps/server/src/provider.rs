use analytify_core::{Account, MusicSource, Pending};
use std::{future::Future, pin::Pin, rc::Rc};

/// Saves a permission that replaces the one before, which is void from then on.
pub type Keep = Rc<dyn Fn(String) -> Pin<Box<dyn Future<Output = ()>>>>;

/// Where people have their music. Tests put an invented one here.
pub trait Provider {
    /// Who shows this key. It is only used for this question and never saved.
    fn whose(&self, access: String) -> Pending<Account>;
    /// Reads for someone who is not there. `None` if this is no permission at all.
    fn source(&self, grant: String, keep: Keep) -> Option<Rc<dyn MusicSource>>;
}
