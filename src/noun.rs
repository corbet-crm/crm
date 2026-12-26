//! The nouns of the relationships family.
//!
//! Every noun lives in one owner's store. A pointer into another family is
//! a [`Reference`], never a copy of that family's data.
//!
//! Erasing a person: they leave every entry; an entry with nobody left is
//! removed; the subject line of an entry that stays is emptied; a note about
//! them is removed, also when it is about others too.
//!
//! When the erased person is the owner of the store, the whole store goes.
//!
//! Erasure follows ids. A name written inside another entry's free text (such
//! as `what` of a promise or `why` of a follow-up) is not found by it: the
//! keeper that offers erasure returns the ids of the entries whose text
//! mentions one of the person's names, so that someone decides about each.
//!
//! Some invariants are refused on reading and offered as `check()` for
//! building; the fields are public, so call it before sending.

use crate::Result;
use crate::convention::address::Address;
use crate::convention::agent::Refusal;
use crate::convention::page::Open;
use crate::convention::time::{Date, Instant};
use crate::id::*;

pub use crate::convention::reference::Reference;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::num::NonZeroU32;

/// A date as `YYYY-MM-DD`, for serde.
mod day {
    use super::*;
    pub fn serialize<S: Serializer>(d: &Date, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.collect_str(d)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Date, D::Error> {
        Date::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

/// An optional date as `YYYY-MM-DD`, for serde.
mod day_opt {
    use super::*;
    pub fn serialize<S: Serializer>(
        d: &Option<Date>,
        s: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        match d {
            Some(d) => s.collect_str(d),
            None => s.serialize_none(),
        }
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(
        d: D,
    ) -> std::result::Result<Option<Date>, D::Error> {
        Option::<String>::deserialize(d)?
            .map(|s| Date::parse(&s).map_err(serde::de::Error::custom))
            .transpose()
    }
}

/// A person, as one owner knows them: the short form the other pieces need.
/// `crmb` keeps the full card as JSContact (RFC 9553). Invariant: at least
/// one name or address. An address may belong to several persons (a
/// household), so an address does not identify a person.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Person {
    pub id: PersonId,
    /// The first is the preferred one.
    pub names: Vec<String>,
    pub addresses: Vec<Address>,
}

/// A company or other group of people.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Organisation {
    pub id: OrganisationId,
    pub name: String,
    /// Its mail and web domains, lowercase.
    pub domains: Vec<String>,
    /// The organisation it is part of.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent: Option<OrganisationId>,
}

/// Reads through [`check`](Interaction::check), writes as derived.
macro_rules! checked {
    ($($noun:ty),+) => {$(
        impl Serialize for $noun {
            fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
                // The derived one (`remote = "Self"`), which this wraps.
                <$noun>::serialize(self, s)
            }
        }
        impl<'de> Deserialize<'de> for $noun {
            fn deserialize<D: Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
                let noun = <$noun>::deserialize(d)?;
                noun.check().map_err(serde::de::Error::custom)?;
                Ok(noun)
            }
        }
    )+};
}

checked!(
    Person,
    Affiliation,
    Interaction,
    Note,
    Relation,
    Promise,
    FollowUp
);

fn require(rule: bool, what: &str) -> Result<()> {
    if rule {
        Ok(())
    } else {
        Err(Refusal::invalid(what))
    }
}

/// Who belongs where: a person's time at an organisation, kept by `crmo`.
/// Erasure removes a person's affiliations. Both ends are inclusive; an absent end is open (not known, or still
/// there). Invariant: `from` is not after `until`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Affiliation {
    pub id: AffiliationId,
    pub person: PersonId,
    pub organisation: OrganisationId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, with = "day_opt", skip_serializing_if = "Option::is_none")]
    pub from: Option<Date>,
    #[serde(default, with = "day_opt", skip_serializing_if = "Option::is_none")]
    pub until: Option<Date>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Reference>,
}

impl Affiliation {
    /// Whether the person belonged to the organisation on that day.
    pub fn covers(&self, on: Date) -> bool {
        self.from.is_none_or(|f| f <= on) && self.until.is_none_or(|u| on <= u)
    }
}

/// Whoever can stand at an end of a tie or a promise: the owner of the
/// store, a person or an organisation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Node {
    Owner,
    Person(PersonId),
    Organisation(OrganisationId),
}

/// The kind of a contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InteractionKind {
    Mail,
    Meeting,
    Call,
    Message,
}

/// Which way a contact went, seen from the owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    Incoming,
    Outgoing,
    /// Both took part (a meeting, a call with no known caller).
    Mutual,
}

/// The part a person had in a contact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Part {
    Sender,
    Recipient,
    Copied,
    Attendee,
}

/// A person in a contact.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Participant {
    pub person: PersonId,
    pub part: Open<Part>,
}

/// One entry of the journal: that there was contact, never what was said.
/// Invariants: at least one person and one source; a source belongs to at
/// most one entry of a store (a meeting seen in mail and in a calendar is
/// one entry with two sources). Erasure: the person leaves `people`; an
/// entry with nobody left is removed; the subject of one that stays is
/// emptied.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self", rename_all = "camelCase")]
pub struct Interaction {
    pub id: InteractionId,
    pub at: Instant,
    pub kind: Open<InteractionKind>,
    pub direction: Direction,
    /// The people other than the owner.
    pub people: Vec<Participant>,
    /// The part the owner had, for example only copied. Absent when the
    /// source does not name the owner (a blind copy, a list).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner_part: Option<Open<Part>>,
    pub sources: Vec<Reference>,
    /// One line; empty when there is none, or after an erasure.
    pub subject: String,
}

/// Something the owner wrote down, kept by `crmj`. It is not a contact.
/// Invariant: it is about at least one. Erasure: a note about an erased
/// person is removed, also when it is about others too (its text may name
/// them).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Note {
    pub id: NoteId,
    pub at: Instant,
    pub about: Vec<Node>,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Reference>,
}

fn token(s: &str, max: usize) -> bool {
    !s.is_empty() && s.len() <= max && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

/// What kind of tie a relation is, a word of lowercase letters and `_`:
/// `knows`, `friend`, `introduced`. Membership of an organisation is not a
/// relation but an [`Affiliation`].
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RelationKind(String);

impl RelationKind {
    pub fn new(s: &str) -> Result<Self> {
        if token(s, 32) {
            Ok(RelationKind(s.to_owned()))
        } else {
            Err(Refusal::invalid("relation kind: 1 to 32 of a-z and _"))
        }
    }
    pub fn knows() -> Self {
        RelationKind("knows".to_owned())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RelationKind {
    type Error = Refusal;
    fn try_from(s: String) -> Result<Self> {
        RelationKind::new(&s)
    }
}

impl From<RelationKind> for String {
    fn from(k: RelationKind) -> String {
        k.0
    }
}

/// A tie between two of the owner, persons and organisations. Between two
/// persons it means they know each other, in either direction. Invariants:
/// `from` and `to` differ; `since` is not after `until`. Erasure: a relation
/// with the person at an end is removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Relation {
    pub id: RelationId,
    pub from: Node,
    pub to: Node,
    pub kind: RelationKind,
    #[serde(default, with = "day_opt", skip_serializing_if = "Option::is_none")]
    pub since: Option<Date>,
    /// The last day it held; absent while it holds.
    #[serde(default, with = "day_opt", skip_serializing_if = "Option::is_none")]
    pub until: Option<Date>,
    /// Where it was learnt; absent when the owner simply said so.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Reference>,
}

/// Where a promise stands. Closed: a new state is a new major version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "lowercase")]
pub enum PromiseState {
    Open,
    Kept {
        #[serde(with = "day")]
        on: Date,
    },
    Dropped {
        #[serde(with = "day")]
        on: Date,
    },
}

/// Who owes whom what, by when. Invariant: `by` and `to` differ. Erasure: a
/// promise by or to the person is removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct Promise {
    pub id: PromiseId,
    /// Who owes.
    pub by: Node,
    /// Who is owed.
    pub to: Node,
    /// One line.
    pub what: String,
    #[serde(default, with = "day_opt", skip_serializing_if = "Option::is_none")]
    pub due: Option<Date>,
    #[serde(flatten)]
    pub state: PromiseState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Reference>,
}

/// When to come back to somebody. Closed: a new kind is a new major version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Schedule {
    Once {
        #[serde(with = "day")]
        on: Date,
    },
    /// On fixed days: `first`, and every `count` units from it, however late
    /// or early it was done (a birthday).
    Every {
        count: NonZeroU32,
        unit: Unit,
        #[serde(with = "day")]
        first: Date,
    },
    /// Due on `first`, then `count` units after the day it was done (staying
    /// in touch).
    After {
        count: NonZeroU32,
        unit: Unit,
        #[serde(with = "day")]
        first: Date,
    },
}

/// The unit of a repeating [`Schedule`]. Closed: a new unit is a new major
/// version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Day,
    Week,
    Month,
    Year,
}

impl Schedule {
    /// The next due day once the follow-up that was due on `due` was done on
    /// `done`, or `None` for a schedule of one time. `Every` gives its first
    /// fixed day after both. A month or year that lacks the day of the month
    /// gives its last day; `Every` returns to the full day afterwards.
    /// Refused past the year 9999.
    pub fn next_due(&self, due: Date, done: Date) -> Result<Option<Date>> {
        match *self {
            Schedule::Once { .. } => Ok(None),
            Schedule::After { count, unit, .. } => {
                units_after(done, i64::from(count.get()), unit).map(Some)
            }
            Schedule::Every { count, unit, first } => {
                let count = i64::from(count.get());
                let past = due.max(done);
                let days = past.days_since_epoch() - first.days_since_epoch();
                // No unit is longer than this, so the step is never too far.
                let longest = match unit {
                    Unit::Day => 1,
                    Unit::Week => 7,
                    Unit::Month => 31,
                    Unit::Year => 366,
                };
                let mut n = (days / (longest * count)).max(0);
                loop {
                    let next = units_after(first, n * count, unit)?;
                    if next > past {
                        return Ok(Some(next));
                    }
                    n += 1;
                }
            }
        }
    }
}

fn units_after(from: Date, count: i64, unit: Unit) -> Result<Date> {
    match unit {
        Unit::Day => Date::from_days_since_epoch(from.days_since_epoch() + count),
        Unit::Week => Date::from_days_since_epoch(from.days_since_epoch() + 7 * count),
        Unit::Month => months_after(from, count),
        Unit::Year => months_after(from, 12 * count),
    }
}

/// The same day of the month `months` later, or that month's last day.
fn months_after(from: Date, months: i64) -> Result<Date> {
    let total = i64::from(from.year()) * 12 + i64::from(from.month()) - 1 + months;
    let year =
        i32::try_from(total / 12).map_err(|_| Refusal::invalid("time: years 0000 to 9999"))?;
    let month = (total % 12) as u8 + 1;
    // Every month has 28 days, so only the year can still be refused.
    (28..=from.day())
        .rev()
        .find_map(|day| Date::new(year, month, day).ok())
        .map_or_else(|| Date::new(year, month, from.day()), Ok)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FollowUpState {
    Open,
    Done,
    Cancelled,
}

/// The intention to come back to a person or an organisation. Invariant:
/// `about` is never the owner. Erasure: a follow-up about the person is
/// removed.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(remote = "Self")]
pub struct FollowUp {
    pub id: FollowUpId,
    pub about: Node,
    pub schedule: Schedule,
    /// The next day it is due; the last one once closed.
    #[serde(with = "day")]
    pub due: Date,
    pub state: FollowUpState,
    /// Why to come back, one line.
    pub why: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<Reference>,
}

/// Whether `from` is not after `until`; an absent end is open.
fn ordered(from: Option<Date>, until: Option<Date>) -> bool {
    from.zip(until).is_none_or(|(from, until)| from <= until)
}

impl Person {
    pub fn check(&self) -> Result<()> {
        require(
            !self.names.is_empty() || !self.addresses.is_empty(),
            "a person has a name or an address",
        )
    }
}

impl Affiliation {
    pub fn check(&self) -> Result<()> {
        require(
            ordered(self.from, self.until),
            "an affiliation does not end before it begins",
        )
    }
}

impl Interaction {
    pub fn check(&self) -> Result<()> {
        require(!self.people.is_empty(), "an interaction names a person")?;
        require(!self.sources.is_empty(), "an interaction has a source")
    }
}

impl Note {
    pub fn check(&self) -> Result<()> {
        require(!self.about.is_empty(), "a note is about something")
    }
}

impl Relation {
    pub fn check(&self) -> Result<()> {
        require(self.from != self.to, "a relation has two different ends")?;
        require(
            ordered(self.since, self.until),
            "a relation does not end before it begins",
        )
    }
}

impl Promise {
    pub fn check(&self) -> Result<()> {
        require(self.by != self.to, "a promise has two different ends")
    }
}

impl FollowUp {
    pub fn check(&self) -> Result<()> {
        require(
            self.about != Node::Owner,
            "a follow-up is never about the owner",
        )
    }
}
