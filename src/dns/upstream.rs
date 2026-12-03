use std::fmt;
use std::net::{Ipv4Addr, SocketAddrV4};

/// Where a profile's listed names are resolved: its own servers (`upstream` in `profile.conf`,
/// else the `.conf`'s `DNS=`), asked through its adapter; or, with neither, the fallback DNS,
/// whose answers still route through the profile's tunnel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Upstream {
    Servers(Vec<SocketAddrV4>),
    Fallback,
}

impl Upstream {
    pub fn choose(configured: &[SocketAddrV4], dns: &[Ipv4Addr]) -> Self {
        if !configured.is_empty() {
            return Upstream::Servers(configured.to_vec());
        }
        if dns.is_empty() {
            return Upstream::Fallback;
        }
        Upstream::Servers(dns.iter().map(|ip| SocketAddrV4::new(*ip, 53)).collect())
    }

    /// The profile's own servers; none for the fallback.
    pub fn servers(&self) -> &[SocketAddrV4] {
        match self {
            Upstream::Servers(servers) => servers,
            Upstream::Fallback => &[],
        }
    }

    pub fn is_fallback(&self) -> bool {
        matches!(self, Upstream::Fallback)
    }
}

impl fmt::Display for Upstream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Upstream::Fallback => f.write_str("the fallback DNS"),
            Upstream::Servers(servers) => {
                let joined: Vec<String> = servers.iter().map(ToString::to_string).collect();
                f.write_str(&joined.join(", "))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn socket(text: &str) -> SocketAddrV4 {
        text.parse().unwrap()
    }

    #[test]
    fn the_setting_wins_then_the_conf_then_the_fallback() {
        let dns = [Ipv4Addr::new(10, 66, 0, 53)];
        let configured = [socket("10.1.0.53:5353")];
        assert_eq!(
            Upstream::choose(&configured, &dns),
            Upstream::Servers(configured.to_vec())
        );
        assert_eq!(
            Upstream::choose(&[], &dns),
            Upstream::Servers(vec![socket("10.66.0.53:53")])
        );
        assert_eq!(Upstream::choose(&[], &[]), Upstream::Fallback);
    }

    #[test]
    fn the_fallback_has_no_servers_of_its_own() {
        assert!(Upstream::Fallback.servers().is_empty());
        assert!(Upstream::Fallback.is_fallback());
        assert_eq!(Upstream::Fallback.to_string(), "the fallback DNS");
        let servers = Upstream::Servers(vec![socket("10.0.0.1:53"), socket("10.0.0.2:53")]);
        assert!(!servers.is_fallback());
        assert_eq!(servers.to_string(), "10.0.0.1:53, 10.0.0.2:53");
    }
}
