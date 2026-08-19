use std::time::Duration;

/// TCP keepalive parameters for a connection socket.
///
/// Creating this value does not enable keepalive by itself. Pass it explicitly to a database
/// driver's connect options to enable keepalive for that connection.
///
/// Parameters unsupported by the target operating system are ignored. Parameters left unset use
/// the operating system defaults.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TcpKeepalive {
    idle: Option<Duration>,
    interval: Option<Duration>,
    retries: Option<u32>,
}

impl TcpKeepalive {
    /// Creates a keepalive configuration that uses operating system defaults.
    pub const fn new() -> Self {
        Self {
            idle: None,
            interval: None,
            retries: None,
        }
    }

    /// Sets the idle time before keepalive probes are sent.
    ///
    /// A zero duration uses the operating system default.
    pub fn with_idle(mut self, idle: Duration) -> Self {
        self.idle = (!idle.is_zero()).then_some(idle);
        self
    }

    /// Sets the interval between keepalive probes.
    ///
    /// A zero duration uses the operating system default.
    pub fn with_interval(mut self, interval: Duration) -> Self {
        self.interval = (!interval.is_zero()).then_some(interval);
        self
    }

    /// Sets the number of failed probes before the connection is considered dead.
    ///
    /// Zero uses the operating system default.
    pub fn with_retries(mut self, retries: u32) -> Self {
        self.retries = (retries != 0).then_some(retries);
        self
    }

    /// Returns the configured idle time, or `None` to use the operating system default.
    pub const fn idle(&self) -> Option<Duration> {
        self.idle
    }

    /// Returns the configured probe interval, or `None` to use the operating system default.
    pub const fn interval(&self) -> Option<Duration> {
        self.interval
    }

    /// Returns the configured retry count, or `None` to use the operating system default.
    pub const fn retries(&self) -> Option<u32> {
        self.retries
    }

    #[cfg(all(
        any(feature = "_rt-tokio", feature = "_rt-async-std", test),
        any(unix, windows)
    ))]
    pub(super) fn to_socket2(self) -> socket2::TcpKeepalive {
        let mut keepalive = socket2::TcpKeepalive::new();

        if let Some(idle) = self.idle {
            keepalive = keepalive.with_time(idle);
        }

        #[cfg(any(
            target_os = "android",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "fuchsia",
            target_os = "illumos",
            target_os = "ios",
            target_os = "visionos",
            target_os = "linux",
            target_os = "macos",
            target_os = "netbsd",
            target_os = "tvos",
            target_os = "watchos",
            target_os = "windows",
        ))]
        if let Some(interval) = self.interval {
            keepalive = keepalive.with_interval(interval);
        }

        #[cfg(any(
            target_os = "android",
            target_os = "dragonfly",
            target_os = "freebsd",
            target_os = "fuchsia",
            target_os = "illumos",
            target_os = "ios",
            target_os = "visionos",
            target_os = "linux",
            target_os = "macos",
            target_os = "netbsd",
            target_os = "tvos",
            target_os = "watchos",
        ))]
        if let Some(retries) = self.retries {
            keepalive = keepalive.with_retries(retries);
        }

        keepalive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_leave_os_parameters_unchanged() {
        let keepalive = TcpKeepalive::new();

        assert_eq!(keepalive.idle(), None);
        assert_eq!(keepalive.interval(), None);
        assert_eq!(keepalive.retries(), None);
    }

    #[test]
    fn builders_set_parameters_and_zero_restores_defaults() {
        let keepalive = TcpKeepalive::new()
            .with_idle(Duration::from_secs(30))
            .with_interval(Duration::from_secs(10))
            .with_retries(3);

        assert_eq!(keepalive.idle(), Some(Duration::from_secs(30)));
        assert_eq!(keepalive.interval(), Some(Duration::from_secs(10)));
        assert_eq!(keepalive.retries(), Some(3));

        let keepalive = keepalive
            .with_idle(Duration::ZERO)
            .with_interval(Duration::ZERO)
            .with_retries(0);

        assert_eq!(keepalive, TcpKeepalive::new());
    }
}
