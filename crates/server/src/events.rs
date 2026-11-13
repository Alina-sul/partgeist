//! Fan-out of job events to every connected browser (SSE) and, in the desktop app, the window.

use std::convert::Infallible;
use std::sync::Arc;

use axum::response::sse::{Event, KeepAlive, Sse};
use futures_util::stream::{Stream, StreamExt};
use partgeist_core::jobs::Listeners;
use partgeist_core::models::{Job, JobDelta};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

/// How many events a slow client may lag behind before it starts missing some.
const CHANNEL_CAPACITY: usize = 256;

/// Event names on the wire; the UI's `onJob` / `onJobDelta` subscribe to these.
pub const JOB_EVENT: &str = "job";
pub const DELTA_EVENT: &str = "delta";

#[derive(Clone)]
enum Message {
    Job(Arc<Job>),
    Delta(Arc<JobDelta>),
}

/// Cloneable handle; every clone publishes to the same subscribers.
#[derive(Clone)]
pub struct EventHub {
    tx: broadcast::Sender<Message>,
}

impl Default for EventHub {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHub {
    pub fn new() -> Self {
        Self { tx: broadcast::channel(CHANNEL_CAPACITY).0 }
    }

    pub fn job(&self, job: &Job) {
        let _ = self.tx.send(Message::Job(Arc::new(job.clone())));
    }

    pub fn delta(&self, delta: &JobDelta) {
        let _ = self.tx.send(Message::Delta(Arc::new(delta.clone())));
    }

    /// Core listeners that publish straight into this hub.
    pub fn listeners(&self) -> Listeners {
        let (job_hub, delta_hub) = (self.clone(), self.clone());
        Listeners {
            job: Arc::new(move |job| job_hub.job(job)),
            delta: Arc::new(move |delta| delta_hub.delta(delta)),
        }
    }

    pub fn sse(&self) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
        let stream = BroadcastStream::new(self.tx.subscribe()).filter_map(|msg| async move {
            let event = match msg {
                Ok(Message::Job(job)) => Event::default().event(JOB_EVENT).json_data(&*job),
                Ok(Message::Delta(delta)) => Event::default().event(DELTA_EVENT).json_data(&*delta),
                // Lagged: the client re-fetches recent jobs on reconnect; skip the gap marker.
                Err(_) => return None,
            };
            event.ok().map(Ok)
        });
        Sse::new(stream).keep_alive(KeepAlive::default())
    }
}
