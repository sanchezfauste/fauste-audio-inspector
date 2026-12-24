//! Analysing many files at once.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use fi_decode::OpenError;

use crate::{Report, analyze};

/// How a job ended.
#[derive(Debug)]
pub enum JobResult {
    Report(Box<Report>),
    NotOpened(OpenError),
    Cancelled,
    /// A bug in the analysis. The other jobs go on.
    Crashed,
}

impl From<Result<Option<Report>, OpenError>> for JobResult {
    /// What [`analyze`] gave.
    fn from(result: Result<Option<Report>, OpenError>) -> Self {
        match result {
            Ok(Some(report)) => Self::Report(Box::new(report)),
            Ok(None) => Self::Cancelled,
            Err(error) => Self::NotOpened(error),
        }
    }
}

/// A file that waits or is being analysed.
#[derive(Debug, Clone)]
pub struct Job(Arc<AtomicBool>);

impl Job {
    /// Ends the job soon, or before it begins.
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Threads that analyse one file each.
pub struct Pool(rayon::ThreadPool);

impl Pool {
    /// By default, one thread fewer than there are cores, to leave the
    /// computer usable.
    pub fn new(threads: Option<usize>) -> std::io::Result<Self> {
        let cores = std::thread::available_parallelism().map_or(1, usize::from);
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads.unwrap_or(cores - 1).max(1))
            .thread_name(|n| format!("analysis-{n}"))
            .build()
            .map(Self)
            .map_err(std::io::Error::other)
    }

    /// Analyses a file when its turn comes. `done` is always called, once,
    /// from one of the threads.
    pub fn submit(&self, path: PathBuf, done: impl FnOnce(JobResult) + Send + 'static) -> Job {
        self.run(move |cancel| analyze(&path, cancel).into(), done)
    }

    /// Does other work with the same rules: `work` ends soon when its flag is
    /// set.
    pub fn run(
        &self,
        work: impl FnOnce(&AtomicBool) -> JobResult + Send + 'static,
        done: impl FnOnce(JobResult) + Send + 'static,
    ) -> Job {
        let job = Job(Arc::default());
        let cancel = Arc::clone(&job.0);
        // First come, first served: results appear in the order of the list.
        self.0.spawn_fifo(move || {
            let result = if cancel.load(Ordering::Relaxed) {
                JobResult::Cancelled
            } else {
                catch_unwind(AssertUnwindSafe(|| work(&cancel))).unwrap_or(JobResult::Crashed)
            };
            done(result);
        });
        job
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use std::sync::mpsc::channel;

    use super::*;

    #[test]
    fn a_panic_is_an_answer_and_the_others_go_on() {
        let pool = Pool::new(Some(1)).unwrap();
        let (tx, rx) = channel();
        let done = |tx: &std::sync::mpsc::Sender<_>| {
            let tx = tx.clone();
            move |result| tx.send(result).unwrap()
        };
        pool.run(|_| panic!("on purpose"), done(&tx));
        pool.run(|_| JobResult::Cancelled, done(&tx));
        assert!(matches!(rx.recv().unwrap(), JobResult::Crashed));
        assert!(matches!(rx.recv().unwrap(), JobResult::Cancelled));
    }

    #[test]
    fn a_cancelled_job_says_so() {
        let pool = Pool::new(Some(1)).unwrap();
        let (tx, rx) = channel();
        let (go, wait) = channel::<()>();
        pool.run(
            move |_| {
                wait.recv().unwrap();
                JobResult::Cancelled
            },
            |_| {},
        );
        // Still waiting behind the first one.
        let job = pool.submit(PathBuf::from("/nowhere"), move |r| tx.send(r).unwrap());
        job.cancel();
        go.send(()).unwrap();
        assert!(matches!(rx.recv().unwrap(), JobResult::Cancelled));
    }

    #[test]
    fn every_job_gets_one_answer() {
        let pool = Pool::new(Some(3)).unwrap();
        let (tx, rx) = channel();
        for _ in 0..20 {
            let tx = tx.clone();
            pool.submit(PathBuf::from("/nowhere"), move |r| tx.send(r).unwrap());
        }
        drop(tx);
        let results: Vec<_> = rx.iter().collect();
        assert_eq!(results.len(), 20);
        assert!(results.iter().all(|r| matches!(r, JobResult::NotOpened(_))));
    }
}
