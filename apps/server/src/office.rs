use crate::House;
use analytify_core::Moment;
use analytify_storage::StoreError;
use chrono::{DateTime, Local, Offset, Utc};
use std::{future::Future, pin::Pin, rc::Rc, thread};
use tokio::{
    sync::{mpsc, oneshot},
    task::{LocalSet, spawn_local},
};

type Work = Pin<Box<dyn Future<Output = ()>>>;
type Job = Box<dyn FnOnce(Rc<House>) -> Work + Send>;

/// The way to the house from every request. All jobs share one thread and only take turns while one
/// waits for the network, so reading and saving always belong together.
#[derive(Clone)]
pub struct Office {
    jobs: mpsc::Sender<Job>,
}

fn moment(at: DateTime<Local>) -> Moment {
    let seconds = at.offset().fix().local_minus_utc();
    Moment::from_utc(at.timestamp_millis(), (seconds / 60) as i16)
}

/// The time on the clock of the server.
pub fn here() -> Moment {
    moment(Utc::now().with_timezone(&Local))
}

/// A timestamp such as `2026-05-14T10:00:00Z` on the clock of the server.
pub(crate) fn local(text: &str) -> Option<Moment> {
    let at = DateTime::parse_from_rfc3339(text).ok()?;
    Some(moment(at.with_timezone(&Local)))
}

impl Office {
    pub fn open(
        house: impl FnOnce() -> Result<House, StoreError> + Send + 'static,
    ) -> Result<Self, StoreError> {
        let (jobs, mut waiting) = mpsc::channel::<Job>(64);
        let (opened, open) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let house = match house() {
                Ok(house) => Rc::new(house),
                Err(error) => return opened.send(Err(error)).unwrap_or_default(),
            };
            let _ = opened.send(Ok(()));
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build();
            let runtime = runtime.expect("the system gives every program a network");
            LocalSet::new().block_on(&runtime, async {
                while let Some(job) = waiting.recv().await {
                    spawn_local(job(house.clone()));
                }
            });
        });
        open.recv().map_err(|_| StoreError::Blocked)??;
        Ok(Self { jobs })
    }

    /// Does something with the house. `None` if nobody is there any more.
    pub async fn ask<T, F>(&self, work: impl FnOnce(Rc<House>) -> F + Send + 'static) -> Option<T>
    where
        T: Send + 'static,
        F: Future<Output = T> + 'static,
    {
        let (answer, result) = oneshot::channel();
        let job: Job = Box::new(|house| {
            let work = work(house);
            Box::pin(async {
                // Whoever asked may have hung up.
                let _ = answer.send(work.await);
            })
        });
        self.jobs.send(job).await.ok()?;
        result.await.ok()
    }

    /// Starts a round for everyone whose turn it is and does not wait for the answers. `false` if
    /// the data can't be read.
    pub async fn start_rounds(&self) -> bool {
        let started = self.ask(|house| async move {
            for id in house.due().await? {
                let house = house.clone();
                spawn_local(async move {
                    if house.pull(&id).await.is_err() {
                        eprintln!("The result of a round could not be saved");
                    }
                });
            }
            Ok::<_, StoreError>(())
        });
        matches!(started.await, Some(Ok(())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_of_a_play_is_read_and_nonsense_is_not() {
        let at = local("2026-05-14T10:00:00.250Z").unwrap();
        assert_eq!(at.utc_ms, 1_778_752_800_250);
        assert_eq!(at.offset_minutes, moment(Local::now()).offset_minutes);
        assert_eq!(local("yesterday"), None);
    }
}
