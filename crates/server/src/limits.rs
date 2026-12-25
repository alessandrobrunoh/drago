//! How often the same address can ask for something, against who tries many
//! passwords or creates many accounts.

use std::{
    net::{IpAddr, Ipv6Addr},
    sync::Mutex,
    time::{Duration, Instant},
};

use bevy::platform::collections::HashMap;

/// At most `most` requests from each address in every period.
pub struct Limit {
    most: u32,
    period: Duration,
    seen: Mutex<Seen>,
}

struct Seen {
    counts: HashMap<IpAddr, u32>,
    since: Instant,
}

impl Limit {
    pub fn new(most: u32, period: Duration) -> Self {
        Self {
            most,
            period,
            seen: Mutex::new(Seen {
                counts: HashMap::default(),
                since: Instant::now(),
            }),
        }
    }

    /// Counts a request and says whether it can go on.
    pub fn allows(&self, address: IpAddr) -> bool {
        self.allows_at(address, Instant::now())
    }

    fn allows_at(&self, address: IpAddr, now: Instant) -> bool {
        // A panic elsewhere cannot leave the counts half written.
        let mut seen = self
            .seen
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // Everybody starts again together, so old addresses never pile up.
        if now.duration_since(seen.since) >= self.period {
            seen.counts.clear();
            seen.since = now;
        }
        let count = seen.counts.entry(owner(address)).or_default();
        *count = count.saturating_add(1);
        *count <= self.most
    }
}

/// Who has an IPv6 address usually has all those with the same first half.
fn owner(address: IpAddr) -> IpAddr {
    match address.to_canonical() {
        IpAddr::V6(address) => Ipv6Addr::from_bits(address.to_bits() >> 64 << 64).into(),
        address => address,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINUTE: Duration = Duration::from_secs(60);

    fn address(text: &str) -> IpAddr {
        text.parse().unwrap()
    }

    #[test]
    fn each_address_has_its_own_count() {
        let limit = Limit::new(2, MINUTE);
        let start = Instant::now();
        let (anna, bruno) = (address("203.0.113.1"), address("203.0.113.2"));
        assert!(limit.allows_at(anna, start));
        assert!(limit.allows_at(anna, start));
        assert!(!limit.allows_at(anna, start));
        assert!(limit.allows_at(bruno, start));
        assert!(limit.allows_at(anna, start + MINUTE));
    }

    #[test]
    fn changing_ipv6_address_does_not_help() {
        let limit = Limit::new(1, MINUTE);
        let start = Instant::now();
        assert!(limit.allows_at(address("2001:db8:1:2::1"), start));
        assert!(!limit.allows_at(address("2001:db8:1:2:ffff::9"), start));
        assert!(limit.allows_at(address("2001:db8:1:3::1"), start));
    }
}
