//! Commits kept from a thread of their own: [`Writer::keep`] returns at
//! once, so that recording a version never holds up editing.

use crate::{Prepared, Result, SqliteStore, VcsError};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

enum Job {
    Keep(Prepared),
    /// Answered once every commit asked before is kept.
    Flush(Sender<()>),
}

pub struct Writer {
    jobs: Sender<Job>,
    /// What each commit kept came to, in order.
    pub kept: Receiver<(crate::Commit, Result<()>)>,
}

impl Writer {
    /// A writer keeping commits in the store in `dir` (see
    /// [`SqliteStore::open`]), which it opens on its thread.
    pub fn spawn(dir: PathBuf) -> Result<Writer> {
        let store = SqliteStore::open(&dir)?;
        let (jobs, rx) = channel::<Job>();
        let (done, kept) = channel();
        std::thread::Builder::new()
            .name("massif vcs".into())
            .spawn(move || {
                for job in rx {
                    match job {
                        Job::Keep(p) => {
                            let outcome = crate::persist(&store, &p);
                            if let Err(e) = &outcome {
                                log::warn!("version {} not kept: {e}", p.commit.id.short());
                            }
                            let _ = done.send((p.commit, outcome));
                        }
                        Job::Flush(answer) => {
                            let _ = answer.send(());
                        }
                    }
                }
            })
            .map_err(|e| VcsError::Store(e.to_string()))?;
        Ok(Writer { jobs, kept })
    }

    /// Keeps a commit after those asked before; what it came to arrives in
    /// [`Writer::kept`].
    pub fn keep(&self, prepared: Prepared) {
        let _ = self.jobs.send(Job::Keep(prepared));
    }

    /// Waits until every commit asked for so far is kept.
    pub fn flush(&self) {
        let (tx, rx) = channel();
        if self.jobs.send(Job::Flush(tx)).is_ok() {
            let _ = rx.recv();
        }
    }
}
