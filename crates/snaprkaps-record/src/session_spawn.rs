//! Starts the recording thread so that the caller hears back even when it cannot start.

use std::sync::{Arc, Mutex};
use std::thread::{Builder, JoinHandle};

/// Run `work` on a new thread and hand its result to `on_done` there. When Windows cannot start
/// the thread, `on_done` gets the error on this thread instead, so the bar never waits forever.
pub(crate) fn spawn_or_report<T, F>(
    thread: Builder,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    on_done: F,
) -> Option<JoinHandle<()>>
where
    T: Send + 'static,
    F: FnOnce(Result<T, String>) + Send + 'static,
{
    // Shared, because a failed spawn drops the closure and everything it owns.
    let done = Arc::new(Mutex::new(Some(on_done)));
    let theirs = Arc::clone(&done);
    match thread.spawn(move || report(&theirs, work())) {
        Ok(join) => Some(join),
        Err(e) => {
            report(
                &done,
                Err(format!("Cannot start the recording thread: {e}")),
            );
            None
        }
    }
}

fn report<T, F: FnOnce(Result<T, String>)>(slot: &Mutex<Option<F>>, res: Result<T, String>) {
    let hook = slot.lock().ok().and_then(|mut s| s.take());
    if let Some(hook) = hook {
        hook(res);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::thread::Builder;

    use super::spawn_or_report;

    #[test]
    fn recorder_thread_result_reaches_the_caller() {
        let (tx, rx) = mpsc::channel();
        let join = spawn_or_report(Builder::new(), || Ok(7), move |r| tx.send(r).unwrap());
        join.expect("thread started").join().unwrap();
        assert_eq!(rx.try_iter().collect::<Vec<_>>(), [Ok(7)]);
    }

    #[test]
    fn recorder_thread_that_cannot_start_reports_the_error_once() {
        let (tx, rx) = mpsc::channel();
        // A stack larger than the address space: Windows refuses to start the thread.
        let thread = Builder::new().stack_size(1 << 48);
        let join = spawn_or_report(thread, || Ok(7), move |r| tx.send(r).unwrap());
        assert!(join.is_none());
        let got: Vec<Result<i32, String>> = rx.try_iter().collect();
        assert_eq!(got.len(), 1);
        assert!(got[0].as_ref().unwrap_err().contains("recording thread"));
    }
}
