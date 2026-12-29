//! Stopping on a signal.
//!
//! `systemctl stop`, and so a logout, sends SIGTERM; Ctrl+C sends SIGINT. By
//! default either one ends the process at once, and what has not reached the
//! disk is lost. Here they ask the daemon to stop instead: `main.rs` takes no
//! more calls, handles what it has accepted and saves the history.
//!
//! Catching a signal means that it no longer ends the process by itself, so
//! the same code makes sure that the process still ends: at the second signal,
//! or [`STOP_LIMIT`] after the first one, even if the daemon is stuck.

use std::future::{Future, pending};
use std::time::Duration;

use iced::futures::channel::oneshot;
use tokio::signal::unix::{Signal, SignalKind, signal};

/// The longest that a stop may take, from the signal to the end of the
/// process. systemd waits 90 seconds by default before it kills.
pub const STOP_LIMIT: Duration = Duration::from_secs(10);

/// The signals that ask the daemon to stop.
pub struct Signals {
    /// `None` if it could not be caught: it then ends the process as usual.
    terminate: Option<Signal>,
    interrupt: Option<Signal>,
}

impl Signals {
    /// Catches the signals from now on. Needs a tokio runtime.
    pub fn catch() -> Self {
        let catch = |kind| match signal(kind) {
            Ok(signal) => Some(signal),
            Err(err) => {
                tracing::warn!(
                    error = %err,
                    "ratatoskr: cannot catch a stop signal — a stop may lose the last changes"
                );
                None
            }
        };
        Self {
            terminate: catch(SignalKind::terminate()),
            interrupt: catch(SignalKind::interrupt()),
        }
    }

    /// Waits for the next one.
    async fn next(&mut self) {
        async fn one(signal: &mut Option<Signal>) {
            match signal {
                Some(signal) => {
                    signal.recv().await;
                }
                None => pending().await,
            }
        }
        tokio::select! {
            () = one(&mut self.terminate) => {}
            () = one(&mut self.interrupt) => {}
        }
    }

    /// Returns a future that ends at the first signal, and starts the task
    /// that ends the process if the stop does not. Needs a tokio runtime.
    pub fn first(mut self) -> impl Future<Output = ()> {
        let (asked, stop) = oneshot::channel();
        tokio::spawn(async move {
            self.next().await;
            tracing::info!("ratatoskr: asked to stop");
            let _ = asked.send(());
            give_up(self.next(), STOP_LIMIT).await;
            tracing::warn!("ratatoskr: stopping now, without waiting for the rest");
            // Success, as for a signal that nothing catches: the stop was
            // asked for, so systemd must not start the daemon again.
            std::process::exit(0);
        });
        async move {
            // An error means that the task is gone with the runtime, which
            // is not a request to stop.
            if stop.await.is_err() {
                pending::<()>().await;
            }
        }
    }
}

/// Waits for the second signal, but no longer than `limit`.
async fn give_up(second: impl Future<Output = ()>, limit: Duration) {
    let _ = tokio::time::timeout(limit, second).await;
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::*;

    /// Sends the signal to this test process. Caught signals do not end it.
    fn send(signal: &str) {
        let status = Command::new("kill")
            .args(["-s", signal, &std::process::id().to_string()])
            .status();
        assert!(status.expect("the kill program").success());
    }

    #[tokio::test]
    async fn sigterm_and_sigint_are_caught_and_reported() {
        for name in ["TERM", "INT"] {
            let mut signals = Signals::catch();
            assert!(signals.terminate.is_some() && signals.interrupt.is_some());
            send(name);
            tokio::time::timeout(Duration::from_secs(10), signals.next())
                .await
                .expect("the signal arrives");
        }
    }

    #[tokio::test]
    async fn a_second_signal_ends_the_wait_at_once() {
        let hour = Duration::from_secs(3600);
        tokio::time::timeout(Duration::from_secs(10), give_up(async {}, hour))
            .await
            .expect("no wait for the limit");
    }

    #[tokio::test]
    async fn a_stop_that_takes_too_long_is_given_up() {
        let limit = Duration::from_millis(10);
        tokio::time::timeout(Duration::from_secs(10), give_up(pending(), limit))
            .await
            .expect("the limit ends the wait");
    }
}
