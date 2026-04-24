use super::ServeUpdate;

/// Listens for Unix user-defined signals so external tools can drive `dx serve` without the TUI.
///
/// - `SIGUSR1` triggers a full rebuild (same as pressing `r`).
/// - `SIGUSR2` toggles automatic rebuilds on/off (same as pressing `p`).
///
/// On non-Unix platforms the listener never resolves, so it's a no-op inside `tokio::select!`.
pub(crate) struct SignalListener {
    #[cfg(unix)]
    sigusr1: tokio::signal::unix::Signal,
    #[cfg(unix)]
    sigusr2: tokio::signal::unix::Signal,
}

impl SignalListener {
    pub(crate) fn new() -> crate::Result<Self> {
        #[cfg(unix)]
        {
            use tokio::signal::unix::{SignalKind, signal};
            Ok(Self {
                sigusr1: signal(SignalKind::user_defined1())?,
                sigusr2: signal(SignalKind::user_defined2())?,
            })
        }

        #[cfg(not(unix))]
        {
            Ok(Self {})
        }
    }

    pub(crate) async fn wait(&mut self) -> ServeUpdate {
        #[cfg(unix)]
        {
            tokio::select! {
                _ = self.sigusr1.recv() => ServeUpdate::RequestRebuild,
                _ = self.sigusr2.recv() => ServeUpdate::ToggleShouldRebuild,
            }
        }

        #[cfg(not(unix))]
        {
            std::future::pending().await
        }
    }
}
