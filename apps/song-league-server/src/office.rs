use crate::House;
use analytify_members::{Problem, Secret};
use analytify_storage::StoreError;
use std::{future::Future, pin::Pin, rc::Rc, thread};
use tokio::sync::{mpsc, oneshot};

type Work = Pin<Box<dyn Future<Output = ()>>>;
type Job = Box<dyn FnOnce(Rc<House>) -> Work + Send>;

/// The way to the house from every request. One thread does one job after the other, so two
/// requests never get in each other's way.
#[derive(Clone)]
pub struct Office {
    jobs: mpsc::Sender<Job>,
}

/// The time in UTC in milliseconds.
pub fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

pub fn chance() -> [u8; 32] {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).expect("secrets need a safe source of chance");
    bytes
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
            let runtime = tokio::runtime::Builder::new_current_thread().build();
            let runtime = runtime.expect("a thread without a network always starts");
            runtime.block_on(async {
                while let Some(job) = waiting.recv().await {
                    job(house.clone()).await;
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

    /// A link for the owner.
    pub async fn link(&self) -> Option<Result<Secret, Problem>> {
        self.ask(|house| async move { house.club.first_link(chance(), now()).await })
            .await
    }
}
