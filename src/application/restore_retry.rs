use std::collections::BTreeMap;
use std::time::{Duration, SystemTime};

use crate::profile::ProfileName;

/// The restores still to do in the first `WINDOW` after the start: at boot the service often
/// starts before Windows has given the network a DNS server, so a restore waits for one, and
/// a failed try is tried again every `INTERVAL`. After the window a try that fails is the last;
/// a Connect or Disconnect of the profile ends its retries.
pub struct RestoreRetry {
    deadline: SystemTime,
    pending: BTreeMap<ProfileName, SystemTime>,
}

impl RestoreRetry {
    pub const INTERVAL: Duration = Duration::from_secs(5);
    pub const WINDOW: Duration = Duration::from_secs(30);

    pub fn new(start: SystemTime) -> Self {
        Self {
            deadline: start + Self::WINDOW,
            pending: BTreeMap::new(),
        }
    }

    /// Whether the window is over at `now`: a restore no longer waits, and a failure is final.
    pub fn over(&self, now: SystemTime) -> bool {
        now >= self.deadline
    }

    /// `name` waits for the network: it is due again at the next check.
    pub fn wait(&mut self, name: &ProfileName, now: SystemTime) {
        self.pending.insert(name.clone(), now);
    }

    /// `name` is tried again one `INTERVAL` after `now`, unless the window is over; returns
    /// whether it will be.
    pub fn postpone(&mut self, name: &ProfileName, now: SystemTime) -> bool {
        if self.over(now) {
            self.pending.remove(name);
            return false;
        }
        self.pending.insert(name.clone(), now + Self::INTERVAL);
        true
    }

    /// The profiles to try again at `now`; at the deadline every one gets its last try.
    pub fn due(&self, now: SystemTime) -> Vec<ProfileName> {
        self.pending
            .iter()
            .filter(|(_, at)| **at <= now || self.over(now))
            .map(|(name, _)| name.clone())
            .collect()
    }

    pub fn forget(&mut self, name: &str) {
        self.pending.retain(|pending, _| pending.as_str() != name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    fn secs(n: u64) -> SystemTime {
        UNIX_EPOCH + Duration::from_secs(n)
    }

    #[test]
    fn retries_every_five_seconds_for_thirty_seconds_until_forgotten() {
        let acme = ProfileName::parse("AcmeCorp").unwrap();
        let mut retry = RestoreRetry::new(secs(0));
        assert!(retry.due(secs(0)).is_empty());
        retry.wait(&acme, secs(0));
        assert_eq!(retry.due(secs(1)), vec![acme.clone()]);
        assert!(retry.postpone(&acme, secs(0)));
        assert!(retry.due(secs(4)).is_empty());
        assert_eq!(retry.due(secs(5)), vec![acme.clone()]);
        assert!(retry.postpone(&acme, secs(28)));
        assert!(!retry.over(secs(29)));
        assert_eq!(retry.due(secs(30)), vec![acme.clone()]);
        assert!(!retry.postpone(&acme, secs(30)));
        assert!(retry.due(secs(10_000)).is_empty());

        assert!(retry.postpone(&acme, secs(20)));
        retry.forget("AcmeCorp");
        assert!(retry.due(secs(10_000)).is_empty());
    }
}
