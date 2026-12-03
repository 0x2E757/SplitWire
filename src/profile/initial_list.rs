use super::{CheckLevel, ImportCheck};
use crate::list::{ListSet, ListTarget};
use crate::net::Ipv4Net;

/// A new profile's first `routes.txt`, from its `.conf`'s `AllowedIPs`: every network in the
/// file's order, but those another profile already lists (a name belongs to one profile).
/// A replace keeps the stored list, so it has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InitialList {
    pub entries: Vec<ListTarget>,
    /// The networks left out, each with the reason the list would refuse it.
    pub skipped: Vec<(ListTarget, String)>,
}

impl InitialList {
    pub fn of(profile: &str, allowed: &[Ipv4Net], lists: &ListSet) -> Self {
        let mut list = Self::default();
        for net in allowed {
            let target = ListTarget::Network(*net);
            match lists.check_add(profile, &target.to_string()) {
                Ok(_) => list.entries.push(target),
                Err(reason) => list.skipped.push((target, reason)),
            }
        }
        list
    }

    /// The file's text: one entry per line.
    pub fn text(&self) -> String {
        self.entries.iter().map(|e| format!("{e}\n")).collect()
    }

    /// What the import review tells about it.
    pub fn checks(&self) -> Vec<ImportCheck> {
        let mut checks = Vec::new();
        if !self.entries.is_empty() {
            let entries: Vec<String> = self.entries.iter().map(ToString::to_string).collect();
            checks.push(ImportCheck {
                level: CheckLevel::Info,
                title: "List from AllowedIPs".into(),
                detail: format!(
                    "{} go through the tunnel from the start",
                    entries.join(", ")
                ),
            });
        }
        for (target, reason) in &self.skipped {
            checks.push(ImportCheck {
                level: CheckLevel::Info,
                title: format!("{target} is left out of the list"),
                detail: reason.clone(),
            });
        }
        checks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nets(texts: &[&str]) -> Vec<Ipv4Net> {
        texts.iter().map(|t| t.parse().unwrap()).collect()
    }

    #[test]
    fn every_network_starts_the_list_but_another_profiles() {
        let lists = ListSet::load([("AcmeCorp", "corp.com\n10.0.0.0/8\n")]);
        let list = InitialList::of(
            "Partner",
            &nets(&["203.0.113.21/32", "10.0.0.0/8", "172.20.0.0/16"]),
            &lists,
        );
        assert_eq!(list.text(), "203.0.113.21\n172.20.0.0/16\n");
        let checks: Vec<String> = list.checks().iter().map(ToString::to_string).collect();
        assert_eq!(
            checks,
            [
                "List from AllowedIPs: 203.0.113.21, 172.20.0.0/16 go through the tunnel from \
                 the start",
                "10.0.0.0/8 is left out of the list: also in AcmeCorp line 2: a name belongs to \
                 one profile",
            ]
        );
    }

    #[test]
    fn no_allowed_ips_is_an_empty_list_and_no_check() {
        let list = InitialList::of("Partner", &[], &ListSet::default());
        assert_eq!(list.text(), "");
        assert!(list.checks().is_empty());
    }
}
