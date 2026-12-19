//! Durable, host-only charter registry. Members are authenticated slot names,
//! not display names or live connection IDs. Never put this structure in a
//! client snapshot; the host projects the public types in `guild` instead.
//!
//! The host owns invitation consent and records each successful Wen sale once
//! in the same save operation as the seller's workshop receipt. This module
//! takes an explicit clock and does not read the system clock or adjust prices.
pub use crate::guild::{
    COMPANY_CAP as MAX_COMPANIES, MEMBER_CAP as MAX_MEMBERS, TERM_MS, clean_name,
};
use crate::wire::valid_slot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Company {
    pub name: String,
    /// Stable order of admission. The first remaining member leads, including
    /// while offline. Rejoining after leaving places a member at the back.
    pub members: Vec<String>,
    /// Lifetime paid deliveries. Not a spendable balance or a vote count.
    pub lanterns: u32,
    /// Only one distinct contributor can be waiting; the second wins a term.
    pub pledge: Option<String>,
}

impl Company {
    pub fn leader(&self) -> &str {
        self.members.first().map_or("", String::as_str)
    }

    pub fn contributors(&self) -> u8 {
        u8::from(self.pledge.is_some())
    }

    fn includes(&self, slot: &str) -> bool {
        self.members.iter().any(|member| member == slot)
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Term {
    company: String,
    started_ms: u64,
    expires_ms: u64,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Directory {
    // At most 32 entries of eight slots. A single source of truth avoids
    // saving a second index that can disagree after succession or disbanding.
    entries: Vec<Company>,
    term: Option<Term>,
}

impl Directory {
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty() && self.term.is_none()
    }

    pub fn company(&self, slot: &str) -> Option<&Company> {
        self.entries.iter().find(|company| company.includes(slot))
    }

    /// Check a decoded save against the host's slot ledger. Wall-clock aware
    /// callers should use valid_at so future-dated awards are rejected too.
    pub fn valid(&self, exists: impl Fn(&str) -> bool) -> bool {
        self.valid_at(u64::MAX, exists)
    }

    pub fn valid_at(&self, now_ms: u64, exists: impl Fn(&str) -> bool) -> bool {
        if self.entries.len() > MAX_COMPANIES {
            return false;
        }
        let mut names = BTreeSet::new();
        let mut joined = BTreeSet::new();
        for company in &self.entries {
            if clean_name(&company.name).as_ref() != Some(&company.name)
                || !names.insert(company.name.to_ascii_lowercase())
                || !(1..=MAX_MEMBERS).contains(&company.members.len())
                || company
                    .members
                    .iter()
                    .any(|slot| !valid_slot(slot) || !exists(slot) || !joined.insert(slot.as_str()))
            {
                return false;
            }
            if let Some(slot) = &company.pledge
                && (self.term.is_some()
                    || company.lanterns == 0
                    || company.members.len() < 2
                    || !company.includes(slot))
            {
                return false;
            }
        }
        self.term.as_ref().is_none_or(|term| {
            term.started_ms <= now_ms
                && term.started_ms.checked_add(TERM_MS) == Some(term.expires_ms)
                && self.entries.iter().any(|company| {
                    company.name == term.company
                        && company.members.len() >= 2
                        && company.lanterns >= 2
                })
        })
    }

    pub fn create(&mut self, founder: &str, name: &str) -> Result<(), &'static str> {
        if !valid_slot(founder) || self.company(founder).is_some() {
            return Err("Only an unaffiliated traveler may found a company.");
        }
        if self.entries.len() >= MAX_COMPANIES {
            return Err("The company register is full.");
        }
        let name =
            clean_name(name).ok_or("Use 3–20 letters, digits and spaces, including a letter.")?;
        if self
            .entries
            .iter()
            .any(|c| c.name.eq_ignore_ascii_case(&name))
        {
            return Err("A company already has that name.");
        }
        self.entries.push(Company {
            name,
            members: vec![founder.to_owned()],
            lanterns: 0,
            pledge: None,
        });
        Ok(())
    }

    fn inviting_company(&self, leader: &str, target: &str) -> Result<usize, &'static str> {
        if !valid_slot(leader) || !valid_slot(target) || self.company(target).is_some() {
            return Err("Invite an unaffiliated traveler.");
        }
        let index = self
            .entries
            .iter()
            .position(|c| c.leader() == leader)
            .ok_or("Only the company leader may invite members.")?;
        if self.entries[index].members.len() >= MAX_MEMBERS {
            return Err("The company is full.");
        }
        Ok(index)
    }

    pub fn can_invite(&self, leader: &str, target: &str) -> Result<(), &'static str> {
        self.inviting_company(leader, target).map(|_| ())
    }

    /// Called only after the host has verified that the target accepted the
    /// specific live invitation. Revalidate leadership and capacity here too.
    pub fn add(&mut self, leader: &str, accepted_slot: &str) -> Result<(), &'static str> {
        let index = self.inviting_company(leader, accepted_slot)?;
        self.entries[index].members.push(accepted_slot.to_owned());
        Ok(())
    }

    pub fn leave(&mut self, slot: &str) -> Result<(), &'static str> {
        let index = self
            .entries
            .iter()
            .position(|c| c.includes(slot))
            .ok_or("You are not in a company.")?;
        let company = &mut self.entries[index];
        company.members.retain(|m| m != slot);
        if company.members.len() < 2 || company.pledge.as_deref() == Some(slot) {
            company.pledge = None;
        }
        if company.members.len() < 2
            && self
                .term
                .as_ref()
                .is_some_and(|term| term.company == company.name)
        {
            self.term = None;
        }
        if company.members.is_empty() {
            self.entries.remove(index);
        }
        Ok(())
    }

    /// Record exactly one real paid order. Returns true only on a new award.
    /// The second *distinct, current* member triggers the term. No company
    /// banks qualifying pledges during a term; lifetime marks still count.
    pub fn record_commission(&mut self, slot: &str, now_ms: u64) -> bool {
        self.expire(now_ms);
        let Some(company) = self.entries.iter_mut().find(|c| c.includes(slot)) else {
            return false;
        };
        company.lanterns = company.lanterns.saturating_add(1);
        if self.term.is_some() || company.members.len() < 2 {
            return false;
        }
        match company.pledge.as_deref() {
            None => {
                company.pledge = Some(slot.to_owned());
                return false;
            }
            Some(previous) if previous == slot => return false,
            Some(_) => {}
        }
        let Some(expires_ms) = now_ms.checked_add(TERM_MS) else {
            return false;
        };
        self.term = Some(Term {
            company: company.name.clone(),
            started_ms: now_ms,
            expires_ms,
        });
        for entry in &mut self.entries {
            entry.pledge = None;
        }
        true
    }

    /// No countdown is persisted. An offline host consumes term time; a
    /// backwards clock before issuance cannot extend a term past five minutes.
    pub fn expired(&self, now_ms: u64) -> bool {
        self.term
            .as_ref()
            .is_some_and(|term| now_ms < term.started_ms || now_ms >= term.expires_ms)
    }

    pub fn expire(&mut self, now_ms: u64) -> bool {
        if !self.expired(now_ms) {
            return false;
        }
        self.term = None;
        true
    }

    /// The only public projection of a term: canonical name and original
    /// absolute expiry in UTC milliseconds. Never includes a slot identity.
    pub fn steward(&self, now_ms: u64) -> Option<(&str, u64)> {
        self.term
            .as_ref()
            .filter(|_| !self.expired(now_ms))
            .map(|term| (term.company.as_str(), term.expires_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn restart(directory: &Directory, now: u64) -> Directory {
        let snapshot = serde_json::to_vec(directory).unwrap();
        let loaded: Directory = serde_json::from_slice(&snapshot).unwrap();
        assert!(loaded.valid_at(now, |_| true));
        assert_eq!(&loaded, directory);
        loaded
    }

    fn two_companies() -> Directory {
        let mut d = Directory::default();
        d.create("lin", "Dawn Watch").unwrap();
        d.add("lin", "mei").unwrap();
        d.create("ren", "East Wharf").unwrap();
        d.add("ren", "hui").unwrap();
        d
    }

    #[test]
    fn old_host_saves_default_to_no_affiliations_and_no_term() {
        #[derive(Serialize, Deserialize)]
        struct Save {
            schema: u8,
            #[serde(default, skip_serializing_if = "Directory::is_empty")]
            companies: Directory,
        }
        let old = r#"{"schema":1}"#;
        let save: Save = serde_json::from_str(old).unwrap();
        assert_eq!(serde_json::to_string(&save).unwrap(), old);
        assert_eq!(save.companies, Directory::default());
        assert!(save.companies.valid(|_| false));
        assert_eq!(save.companies.steward(0), None);
        assert!(!save.companies.expired(u64::MAX));
        assert!(serde_json::from_str::<Directory>(r#"{"active_client":123}"#).is_err());
    }

    #[test]
    fn canonical_names_and_unique_appointments_are_bounded() {
        let mut d = Directory::default();
        for name in [
            "",
            "A",
            "AB",
            "123",
            "中文",
            "Wind\nGate",
            "Gate!",
            "this company exceeds twenty",
        ] {
            assert!(d.create("lin", name).is_err(), "{name}");
        }
        assert!(d.create("INVALID", "Wind Gate").is_err());
        assert!(d.is_empty());
        d.create("lin", "   Wind    Gate  ").unwrap();
        assert_eq!(d.company("lin").unwrap().name, "Wind Gate");
        assert!(d.create("ren", "wind  GATE").is_err());
        assert!(d.create("lin", "North Watch").is_err());
        for n in 1..MAX_COMPANIES {
            d.create(&format!("captain{n}"), &format!("Watch {n}"))
                .unwrap();
        }
        let full = d.clone();
        assert!(d.create("extra", "South Watch").is_err());
        assert_eq!(d, full);
        d.leave("lin").unwrap();
        d.create("extra", "Wind Gate").unwrap();
        assert!(d.valid(|_| true));
    }

    #[test]
    fn admissions_recheck_authority_and_capacity_and_oldest_remaining_member_leads() {
        let mut d = two_companies();
        let before = d.clone();
        assert!(d.add("mei", "guest").is_err());
        assert!(d.add("lin", "lin").is_err());
        assert!(d.add("lin", "ren").is_err());
        assert!(d.add("lin", "aux").is_err());
        assert!(d.leave("ghost").is_err());
        assert_eq!(d, before);
        assert!(d.can_invite("lin", "guest").is_ok());
        for n in 2..MAX_MEMBERS {
            d.add("lin", &format!("rider{n}")).unwrap();
        }
        assert!(d.add("lin", "guest").is_err());
        assert_eq!(d.company("lin").unwrap().members.len(), MAX_MEMBERS);
        d.leave("lin").unwrap();
        let mut d = restart(&d, 1);
        assert_eq!(d.company("mei").unwrap().leader(), "mei");
        assert!(d.add("lin", "guest").is_err()); // stale pre-succession approval
        d.add("mei", "lin").unwrap();
        d.leave("mei").unwrap();
        assert_eq!(d.company("lin").unwrap().leader(), "rider2");
        for n in 2..MAX_MEMBERS {
            d.leave(&format!("rider{n}")).unwrap();
        }
        assert_eq!(d.company("lin").unwrap().leader(), "lin");
        assert!(d.create("guest", "Dawn Watch").is_err());
        d.leave("lin").unwrap();
        d.create("guest", "Dawn Watch").unwrap();
        assert_eq!(d.company("guest").unwrap().lanterns, 0);
    }

    #[test]
    fn stewardship_needs_distinct_paid_sellers_and_cannot_be_extended_or_banked() {
        let mut d = two_companies();
        assert!(!d.record_commission("outsider", 1));
        assert!(!d.record_commission("lin", 10_000));
        assert!(!d.record_commission("lin", 70_000));
        assert!(!d.record_commission("hui", 130_000));
        assert_eq!(d.company("lin").unwrap().contributors(), 1);
        assert_eq!(d.company("lin").unwrap().lanterns, 2);
        let mut d = restart(&d, 150_000);
        let start = 190_000;
        let end = start + TERM_MS;
        assert!(d.record_commission("mei", start));
        assert_eq!(d.company("lin").unwrap().lanterns, 3);
        assert_eq!(d.steward(start), Some(("Dawn Watch", end)));
        for (i, member) in ["mei", "ren", "hui", "lin"].into_iter().enumerate() {
            let now = start + (i as u64 + 1) * 60_000;
            assert!(!d.record_commission(member, now));
            assert_eq!(d.steward(now), Some(("Dawn Watch", end)));
            assert_eq!(d.company(member).unwrap().contributors(), 0);
        }
        assert_eq!(d.company("ren").unwrap().lanterns, 3);
        let d = restart(&d, end - 1);
        assert!(!d.expired(end - 1));
        assert_eq!(d.steward(end - 1), Some(("Dawn Watch", end)));
        assert!(d.expired(end));
        assert_eq!(d.steward(end), None);
        let mut offline = restart(&d, end + 900_000);
        assert!(offline.expire(end + 900_000));
        assert!(!offline.expire(end + 900_000));
        assert_eq!(offline.steward(end + 900_000), None);
        let mut d = restart(&d, end);
        assert!(!d.record_commission("ren", end));
        assert!(d.record_commission("hui", end + 60_000));
        assert_eq!(
            d.steward(end + 60_000),
            Some(("East Wharf", end + 60_000 + TERM_MS))
        );
    }

    #[test]
    fn solo_sales_are_not_pledges_and_departures_remove_ineligible_claims() {
        let mut d = Directory::default();
        d.create("lin", "Daybreak").unwrap();
        assert!(!d.record_commission("lin", 10));
        assert_eq!(d.company("lin").unwrap().contributors(), 0);
        d.add("lin", "ren").unwrap();
        d.add("lin", "mei").unwrap();
        assert!(!d.record_commission("ren", 20));
        d.leave("ren").unwrap();
        assert_eq!(d.company("lin").unwrap().contributors(), 0);
        assert!(!d.record_commission("mei", 30));
        d.add("lin", "ren").unwrap();
        assert!(d.record_commission("ren", 40));
        d.leave("lin").unwrap();
        assert_eq!(d.steward(41), Some(("Daybreak", 40 + TERM_MS)));
        d.leave("mei").unwrap();
        assert_eq!(d.steward(42), None);
        d.add("ren", "mei").unwrap();
        assert_eq!(d.steward(43), None);
        assert!(!d.record_commission("ren", 44));
        d.leave("mei").unwrap();
        assert_eq!(d.company("ren").unwrap().contributors(), 0);
        d.leave("ren").unwrap();
        assert!(d.is_empty());
    }

    #[test]
    fn restore_rejects_bad_rosters_stale_pledges_unknown_owners_and_clock_forgery() {
        let mut d = two_companies();
        assert!(!d.valid(|slot| slot != "lin"));
        let invalid = |mutator: fn(&mut Directory)| {
            let mut bad = two_companies();
            mutator(&mut bad);
            assert!(!bad.valid(|_| true));
        };
        invalid(|d| d.entries[0].members.clear());
        invalid(|d| d.entries[0].members.push("ren".into()));
        invalid(|d| d.entries[0].members.push("bad slot".into()));
        invalid(|d| d.entries[0].members = (0..=MAX_MEMBERS).map(|n| format!("r{n}")).collect());
        invalid(|d| d.entries[0].name = "east wharf".into());
        invalid(|d| d.entries[0].name = " Dawn Watch".into());
        invalid(|d| d.entries[0].pledge = Some("lin".into()));
        invalid(|d| {
            d.entries[0].lanterns = 3;
            d.entries[0].pledge = Some("hui".into());
        });
        assert!(!d.record_commission("lin", 99));
        assert!(d.record_commission("mei", 100));
        assert!(!d.valid_at(99, |_| true));
        assert!(d.expired(99));
        assert_eq!(d.steward(99), None);
        let mut bad = d.clone();
        bad.term.as_mut().unwrap().expires_ms += 1;
        assert!(!bad.valid(|_| true));
        let mut bad = d.clone();
        bad.term.as_mut().unwrap().company = "Ghosts".into();
        assert!(!bad.valid(|_| true));
        let mut bad = d.clone();
        bad.entries[0].pledge = Some("lin".into());
        assert!(!bad.valid(|_| true));
        assert!(d.expire(u64::MAX));
        assert!(!d.record_commission("lin", u64::MAX - 1));
        assert!(!d.record_commission("mei", u64::MAX));
        assert!(d.valid(|_| true));
        assert_eq!(d.steward(u64::MAX), None);
    }
}
