//! Asks the provider for everyone who switched on collecting.

use crate::{
    House, Keep,
    house::{Collecting, Person, grant_key},
};
use analytify_collect::{KeptSource, Report};
use analytify_core::SourceError;
use analytify_storage::{Change, Engine, Gate, Origin, StoreError};
use std::rc::Rc;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;

/// When to ask again after a problem, and what the app calls it.
fn after(error: SourceError) -> (Option<i64>, &'static str) {
    match error {
        SourceError::Reconnect => (None, "reconnect"),
        SourceError::Denied => (Some(24 * HOUR), "denied"),
        SourceError::UsedUp => (Some(6 * HOUR), "used-up"),
        _ => (Some(5 * MINUTE), "later"),
    }
}

fn next(before: Collecting, report: &Report, now: i64) -> Collecting {
    let trouble = match (report.source, &report.storage) {
        (Some(error), _) => Some(after(error)),
        (None, Some(_)) => Some((Some(5 * MINUTE), "later")),
        (None, None) => None,
    };
    match trouble {
        Some((pause, name)) => Collecting {
            next_ms: pause.map(|pause| now + pause),
            problem: Some(name.into()),
            ..before
        },
        None => Collecting {
            last_ms: Some(now),
            next_ms: Some(now + HOUR),
            problem: None,
            ..before
        },
    }
}

impl House {
    /// Whose turn it is, unless a round is already on its way for them.
    pub async fn due(&self) -> Result<Vec<String>, StoreError> {
        let now = (self.clock)().utc_ms;
        let people = self.people().await?.into_iter();
        let due = people.filter(|person| {
            let next = person.collecting.as_ref().and_then(|c| c.next_ms);
            next.is_some_and(|next| next <= now) && !self.rounds.borrow().contains_key(&person.id)
        });
        Ok(due.map(|person| person.id).collect())
    }

    /// One round for one person: their latest plays, and once a day their lists.
    pub async fn pull(&self, id: &str) -> Result<(), StoreError> {
        let Some(person) = self.person(id).await? else {
            return Ok(());
        };
        if person.collecting.is_none() || self.rounds.borrow().contains_key(id) {
            return Ok(());
        }
        let gate = Rc::new(Gate::new(self.engine.clone()));
        self.rounds.borrow_mut().insert(id.into(), gate.clone());
        let report = self.collect(&person, gate.clone()).await;
        let still_ours = |running: &Rc<Gate>| Rc::ptr_eq(running, &gate);
        if !self.rounds.borrow().get(id).is_some_and(still_ours) {
            // Something else was decided meanwhile.
            return Ok(());
        }
        self.rounds.borrow_mut().remove(id);
        let report = report.unwrap_or_else(|error| Report {
            storage: Some(error),
            ..Report::default()
        });
        let Some(person) = self.person(id).await? else {
            return Ok(());
        };
        let now = (self.clock)().utc_ms;
        let collecting = person.collecting.map(|before| next(before, &report, now));
        let lost = report.source == Some(SourceError::Reconnect);
        let person = Person {
            collecting,
            ..person
        };
        let void = lost.then(|| Change::Remove(grant_key(id)));
        self.save(&person, void.into_iter().collect()).await?;
        if lost {
            self.engine.erase().await
        } else {
            Ok(())
        }
    }

    async fn collect(&self, person: &Person, gate: Rc<Gate>) -> Result<Report, StoreError> {
        let place = grant_key(&person.id);
        let grant = self.engine.read(vec![place.clone()]).await?.remove(0);
        let keep: Keep = {
            let gate = gate.clone();
            Rc::new(move |grant| {
                let (gate, place) = (gate.clone(), place.clone());
                Box::pin(async move {
                    // If this fails, the round still has the new one and the next will say so.
                    let _ = gate.commit(vec![Change::Put(place, grant)]).await;
                })
            })
        };
        let source = grant.and_then(|grant| self.provider.source(grant, keep));
        let Some(source) = source else {
            return Ok(Report {
                source: Some(SourceError::Reconnect),
                ..Report::default()
            });
        };
        let library = self.library(gate, person.account()).await?;
        let kept = KeptSource::open(source, library, Origin::Server).await?;
        Ok(kept.collect().await)
    }
}
