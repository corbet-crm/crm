//! Plain behaviour of the root's own types.

use crm::change::{Change, EventType};
use crm::convention::address::Address;
use crm::convention::envelope::{Actor, Cause, Envelope};
use crm::convention::external::External;
use crm::convention::time::{Date, Instant};
use crm::id::*;
use crm::noun::*;
use crm::page::{Changes, How, Noun, Open};
use crm::{Slot, Stability};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;
use std::fmt::Debug;
use std::num::NonZeroU32;

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + Debug>(value: T) {
    let text = serde_json::to_string(&value).expect("json");
    assert_eq!(serde_json::from_str::<T>(&text).expect(&text), value);
}

fn date(text: &str) -> Date {
    Date::parse(text).expect("a date")
}

fn person() -> PersonId {
    PersonId::from(AnyId::for_test(1))
}

#[test]
fn every_letter_has_a_slot_with_a_meaning() {
    let letters: String = Slot::ALL.iter().map(|s| s.letter()).collect();
    assert_eq!(letters, "abcdefghijklmnopqrstuvwxyz");
    for slot in Slot::ALL {
        assert_eq!(slot.piece(), format!("crm{}", slot.letter()));
        assert!(!slot.promise().is_empty());
        let expected = if matches!(slot, Slot::L | Slot::Y) {
            Stability::NoInterface
        } else {
            Stability::Unstable
        };
        assert_eq!(slot.stability(), expected, "{}", slot.piece());
    }
}

#[test]
fn an_owner_is_a_person_or_a_mailbox() {
    let id = AnyId::for_test(1);
    let by_person = Owner::Person(PersonId::from(id));
    let by_mailbox = Owner::Mailbox(MailboxId::from(id));
    assert_ne!(by_person, by_mailbox);
    assert_eq!(
        serde_json::to_value(by_mailbox).expect("json"),
        json!({ "mailbox": id.to_string() })
    );
    round_trip(by_person);
    round_trip(by_mailbox);
}

#[test]
fn a_relation_kind_is_a_word() {
    assert_eq!(RelationKind::knows().as_str(), "knows");
    assert!(RelationKind::new("Old Friend").is_err());
    assert!(serde_json::from_value::<RelationKind>(json!("")).is_err());
}

#[test]
fn an_affiliation_covers_both_its_ends() {
    let mut a = affiliation();
    assert!(a.covers(date("2026-02-01")) && a.covers(date("2026-03-31")));
    assert!(!a.covers(date("2026-01-31")) && !a.covers(date("2026-04-01")));
    a.until = None;
    assert!(a.covers(date("2099-01-01")));
    round_trip(a);
}

fn affiliation() -> Affiliation {
    Affiliation {
        id: AffiliationId::from(AnyId::for_test(8)),
        person: person(),
        organisation: OrganisationId::from(AnyId::for_test(2)),
        role: None,
        from: Some(date("2026-02-01")),
        until: Some(date("2026-03-31")),
        source: None,
    }
}

#[test]
fn a_node_is_the_owner_a_person_or_an_organisation() {
    assert_eq!(serde_json::to_value(Node::Owner).expect("json"), "owner");
    round_trip(Node::Owner);
    round_trip(Node::Person(person()));
    round_trip(Node::Organisation(OrganisationId::from(AnyId::for_test(2))));
}

#[test]
fn the_nouns_read_back_what_they_write() {
    let organisation = OrganisationId::from(AnyId::for_test(2));
    let source = Reference::new("cal", "calendar_event", AnyId::for_test(9)).expect("a reference");
    let at = Instant::parse("2026-05-04T10:00:00Z").expect("an instant");
    round_trip(Person {
        id: person(),
        names: vec!["Ann Example".into()],
        addresses: vec![Address::parse("ann@example.org").expect("an address")],
    });
    round_trip(Organisation {
        id: organisation,
        name: "Example".into(),
        domains: vec!["example.org".into()],
        parent: None,
    });
    round_trip(Interaction {
        id: InteractionId::from(AnyId::for_test(3)),
        at,
        kind: InteractionKind::Meeting.into(),
        direction: Direction::Mutual,
        people: vec![Participant {
            person: person(),
            part: Part::Attendee.into(),
        }],
        owner_part: Some(Part::Attendee.into()),
        sources: vec![source.clone()],
        subject: String::new(),
    });
    round_trip(Note {
        id: NoteId::from(AnyId::for_test(10)),
        at,
        about: vec![Node::Person(person())],
        text: "text".into(),
        source: None,
    });
    round_trip(Relation {
        id: RelationId::from(AnyId::for_test(4)),
        from: Node::Owner,
        to: Node::Organisation(organisation),
        kind: RelationKind::knows(),
        since: Some(date("2026-01-01")),
        until: Some(date("2026-12-31")),
        source: None,
    });
    round_trip(Promise {
        id: PromiseId::from(AnyId::for_test(5)),
        by: Node::Owner,
        to: Node::Person(person()),
        what: "send the figures".into(),
        due: None,
        state: PromiseState::Kept {
            on: date("2026-05-05"),
        },
        source: Some(source.clone()),
    });
    round_trip(FollowUp {
        id: FollowUpId::from(AnyId::for_test(6)),
        about: Node::Person(person()),
        schedule: Schedule::Every {
            count: NonZeroU32::new(30).expect("not zero"),
            unit: Unit::Day,
            first: date("2026-06-01"),
        },
        due: date("2026-06-01"),
        state: FollowUpState::Open,
        why: "the renewal".into(),
        source: Some(source),
    });
}

#[test]
fn a_change_feed_uses_the_shared_words() {
    let v = json!({
        "items": [{ "noun": "follow_up", "id": AnyId::for_test(7), "how": "removed" }],
        "next": "n",
        "more": false,
    });
    let changes: Changes = serde_json::from_value(v.clone()).expect("changes");
    assert_eq!(serde_json::to_value(changes).expect("json"), v);
    round_trip(How::Merged);
}

fn changes() -> Vec<Change> {
    let owner = Owner::Person(person());
    let at = Instant::parse("2026-05-04T10:00:00Z").expect("an instant");
    let (person, on) = (person(), date("2026-05-04"));
    let promise = PromiseId::from(AnyId::for_test(5));
    vec![
        Change::PersonCreated { owner, person },
        Change::PersonMerged {
            owner,
            person,
            merged: person,
        },
        Change::PersonSplit {
            owner,
            person,
            from: person,
        },
        Change::PersonErased {
            owner,
            person,
            merged: Vec::new(),
        },
        Change::InteractionRecorded {
            owner,
            interaction: InteractionId::from(AnyId::for_test(3)),
            kind: InteractionKind::Call.into(),
            direction: Direction::Incoming,
            at,
            people: vec![Participant {
                person,
                part: Part::Sender.into(),
            }],
        },
        Change::NoteWritten {
            owner,
            note: NoteId::from(AnyId::for_test(10)),
            at,
            about: vec![Node::Person(person)],
        },
        Change::PromiseMade {
            owner,
            promise,
            by: Node::Owner,
            to: Node::Person(person),
            due: None,
        },
        Change::PromiseKept { owner, promise, on },
        Change::PromiseDropped { owner, promise, on },
        Change::FollowUpDue {
            owner,
            follow_up: FollowUpId::from(AnyId::for_test(6)),
            about: Node::Person(person),
            due: on,
        },
    ]
}

fn outside() -> Cause {
    Cause::Outside(External::new("test", "call", "1").expect("external"))
}

#[test]
fn every_event_is_a_well_formed_envelope() {
    let at = Instant::parse("2026-05-04T10:00:00Z").expect("an instant");
    let all = changes();
    let types: Vec<EventType> = all.iter().map(Change::event_type).collect();
    assert_eq!(types, EventType::ALL);
    for change in all {
        let envelope = change
            .envelope_with(Actor::rule("crm.f.due"), outside(), None, at, None)
            .expect("an envelope");
        assert_eq!(
            EventType::from_kind(&envelope.kind),
            Some(change.event_type())
        );
        assert_eq!(envelope.subject, change.subject());
        assert_eq!(envelope.data["owner"], json!(Owner::Person(person())));
        round_trip(envelope);
    }
}

#[test]
fn a_reader_takes_what_a_newer_sender_adds() {
    let at = Instant::parse("2026-05-04T10:00:00Z").expect("an instant");
    let sent = changes()[0]
        .envelope_with(Actor::rule("crm.f.due"), outside(), None, at, None)
        .expect("an envelope");
    let mut wire = serde_json::to_value(sent).expect("json");
    wire["type"] = json!("crm.later_noun.happened");
    wire["laterextension"] = json!("x");
    wire["data"]["kind"] = json!("later_kind");

    let read: Envelope = serde_json::from_value(wire).expect("still an envelope");
    assert_eq!(EventType::from_kind(&read.kind), None);
    let kind: Open<InteractionKind> =
        serde_json::from_value(read.data["kind"].clone()).expect("kept");
    assert_eq!(kind.known(), None);
    assert_eq!(serde_json::to_value(&kind).expect("json"), "later_kind");
}

#[test]
fn a_page_of_changes_with_an_unknown_noun_reads() {
    let v = json!({
        "items": [
            { "noun": "later_noun", "id": AnyId::for_test(7), "how": "later_how" },
            { "noun": "person", "id": AnyId::for_test(8), "how": "merged", "into": AnyId::for_test(9) },
        ],
        "next": "n",
        "more": false,
    });
    let changes: Changes = serde_json::from_value(v.clone()).expect("changes");
    assert_eq!(
        changes.items[0].noun,
        Open::<Noun>::Unknown("later_noun".into())
    );
    assert_eq!(changes.items[1].how, Open::Known(How::Merged));
    assert_eq!(changes.items[1].into, Some(AnyId::for_test(9)));
    assert_eq!(serde_json::to_value(changes).expect("json"), v);
}

#[test]
fn an_unknown_kind_and_part_are_kept_in_an_entry() {
    let v = json!({
        "id": AnyId::for_test(3),
        "at": "2026-05-04T10:00:00.000Z",
        "kind": "later_kind",
        "direction": "mutual",
        "people": [{ "person": AnyId::for_test(1), "part": "later_part" }],
        "sources": [{ "family": "cml", "kind": "message", "id": AnyId::for_test(2) }],
        "subject": "",
    });
    let entry: Interaction = serde_json::from_value(v.clone()).expect("an entry");
    assert_eq!(entry.kind, Open::Unknown("later_kind".into()));
    assert_eq!(entry.people[0].part, Open::Unknown("later_part".into()));
    assert_eq!(serde_json::to_value(&entry).expect("json"), v);
    for (member, wrong) in [
        ("people", json!([])),
        ("sources", json!([])),
        ("direction", json!("later_direction")),
    ] {
        let mut bad = v.clone();
        bad[member] = wrong;
        assert!(
            serde_json::from_value::<Interaction>(bad).is_err(),
            "{member}"
        );
    }
}

fn refused<T: DeserializeOwned>(v: serde_json::Value) -> bool {
    serde_json::from_value::<T>(v).is_err()
}

#[test]
fn two_equal_ends_and_an_empty_subject_of_a_note_are_refused() {
    let id = AnyId::for_test(1);
    let relation = |to: &str| json!({ "id": id, "from": "owner", "to": if to == "owner" { json!("owner") } else { json!({ "person": id }) }, "kind": "knows" });
    assert!(!refused::<Relation>(relation("person")));
    assert!(refused::<Relation>(relation("owner")));
    let promise = |to: serde_json::Value| json!({ "id": id, "by": "owner", "to": to, "what": "x", "state": "open" });
    assert!(!refused::<Promise>(promise(json!({ "person": id }))));
    assert!(refused::<Promise>(promise(json!("owner"))));
    let note = |about: serde_json::Value| json!({ "id": id, "at": "2026-05-04T10:00:00Z", "about": about, "text": "x" });
    assert!(!refused::<Note>(note(json!(["owner"]))));
    assert!(refused::<Note>(note(json!([]))));
}

#[test]
fn a_follow_up_is_never_about_the_owner_nor_every_zero_days() {
    let id = AnyId::for_test(1);
    let v = |about: serde_json::Value, count: u32| {
        json!({
            "id": id, "about": about, "schedule": { "every": { "count": count, "unit": "day", "first": "2026-06-01" } },
            "due": "2026-06-01", "state": "open", "why": "x",
        })
    };
    assert!(!refused::<FollowUp>(v(json!({ "organisation": id }), 1)));
    assert!(refused::<FollowUp>(v(json!("owner"), 1)));
    assert!(refused::<FollowUp>(v(json!({ "person": id }), 0)));
}

#[test]
fn a_promise_state_is_flat_and_closed() {
    let v = json!({
        "id": AnyId::for_test(5), "by": "owner", "to": { "person": AnyId::for_test(1) },
        "what": "x", "state": "dropped", "on": "2026-05-05",
    });
    let promise: Promise = serde_json::from_value(v.clone()).expect("a promise");
    assert_eq!(
        promise.state,
        PromiseState::Dropped {
            on: date("2026-05-05")
        }
    );
    assert_eq!(serde_json::to_value(promise).expect("json"), v);
    let mut later = v.clone();
    later["state"] = json!("later_state");
    assert!(refused::<Promise>(later));
}

#[test]
fn a_promise_without_a_date_has_none_in_its_event() {
    let data = changes()
        .iter()
        .find(|c| c.event_type() == EventType::PromiseMade)
        .expect("made")
        .data();
    assert!(data.get("due").is_none());
}

fn every(count: u32, unit: Unit, first: &str) -> Schedule {
    Schedule::Every {
        count: NonZeroU32::new(count).expect("not zero"),
        unit,
        first: date(first),
    }
}

fn after(count: u32, unit: Unit) -> Schedule {
    Schedule::After {
        count: NonZeroU32::new(count).expect("not zero"),
        unit,
        first: date("2026-01-31"),
    }
}

#[test]
fn fixed_days_stay_however_late_or_early_it_was_done() {
    for (first, count, unit, due, done, next) in [
        // Late, early and on the day: a yearly day stays that day.
        (
            "2026-05-10",
            1,
            Unit::Year,
            "2026-05-10",
            "2026-05-13",
            "2027-05-10",
        ),
        (
            "2026-05-10",
            1,
            Unit::Year,
            "2026-05-10",
            "2026-05-08",
            "2027-05-10",
        ),
        (
            "2026-05-10",
            1,
            Unit::Year,
            "2026-05-10",
            "2026-05-10",
            "2027-05-10",
        ),
        // Missed for years: the next one from today, none piled up.
        (
            "2020-05-10",
            1,
            Unit::Year,
            "2021-05-10",
            "2026-06-01",
            "2027-05-10",
        ),
        (
            "2024-02-29",
            1,
            Unit::Year,
            "2027-02-28",
            "2027-02-28",
            "2028-02-29",
        ),
        (
            "2026-01-31",
            1,
            Unit::Month,
            "2026-02-28",
            "2026-02-28",
            "2026-03-31",
        ),
        (
            "2026-01-05",
            2,
            Unit::Week,
            "2026-01-05",
            "2026-01-20",
            "2026-02-02",
        ),
        (
            "2000-01-01",
            1,
            Unit::Day,
            "2000-01-01",
            "2026-12-31",
            "2027-01-01",
        ),
        (
            "1900-01-31",
            1,
            Unit::Month,
            "1900-01-31",
            "2026-04-30",
            "2026-05-31",
        ),
    ] {
        assert_eq!(
            every(count, unit, first).next_due(date(due), date(done)),
            Ok(Some(date(next))),
            "{first} every {count} {unit:?}, due {due}, done {done}"
        );
    }
}

#[test]
fn the_next_due_day_is_count_units_after_it_was_done() {
    for (done, count, unit, next) in [
        ("2026-01-31", 1, Unit::Day, "2026-02-01"),
        ("2026-01-31", 2, Unit::Week, "2026-02-14"),
        ("2026-01-31", 1, Unit::Month, "2026-02-28"),
        ("2028-01-31", 1, Unit::Month, "2028-02-29"),
        ("2026-01-31", 2, Unit::Month, "2026-03-31"),
        ("2026-01-31", 3, Unit::Month, "2026-04-30"),
        ("2026-01-31", 1, Unit::Year, "2027-01-31"),
        ("2028-02-29", 1, Unit::Month, "2028-03-29"),
        ("2028-02-29", 1, Unit::Year, "2029-02-28"),
        ("2028-02-29", 4, Unit::Year, "2032-02-29"),
        ("2026-12-31", 1, Unit::Day, "2027-01-01"),
        ("2026-12-31", 1, Unit::Week, "2027-01-07"),
        ("2026-12-31", 1, Unit::Month, "2027-01-31"),
        ("2026-11-30", 3, Unit::Month, "2027-02-28"),
        ("2026-12-31", 1, Unit::Year, "2027-12-31"),
    ] {
        assert_eq!(
            after(count, unit).next_due(date("2026-01-31"), date(done)),
            Ok(Some(date(next))),
            "{done} + {count} {unit:?}"
        );
    }
    for unit in [Unit::Day, Unit::Week, Unit::Month, Unit::Year] {
        let (last, day) = (date("9999-12-31"), date("2026-01-31"));
        for schedule in [after(1, unit), every(1, unit, "2026-01-31")] {
            assert!(schedule.next_due(last, last).is_err());
        }
        for schedule in [after(u32::MAX, unit), every(u32::MAX, unit, "2026-01-31")] {
            assert!(schedule.next_due(day, day).is_err());
        }
    }
    let once = Schedule::Once {
        on: date("2026-06-01"),
    };
    assert_eq!(
        once.next_due(date("2026-06-01"), date("2026-06-01")),
        Ok(None)
    );
    assert_eq!(
        serde_json::to_value(after(2, Unit::Week)).expect("json"),
        json!({ "after": { "count": 2, "unit": "week", "first": "2026-01-31" } })
    );
}

#[test]
fn a_tie_and_an_affiliation_do_not_end_before_they_begin() {
    let mut a = affiliation();
    a.until = a.from;
    assert_eq!(a.check(), Ok(()));
    a.until = Some(date("2026-01-31"));
    assert!(a.check().is_err());
    assert!(refused::<Affiliation>(
        serde_json::to_value(a).expect("json")
    ));
    let mut relation: Relation = serde_json::from_value(json!({
        "id": AnyId::for_test(4), "from": "owner", "to": { "person": AnyId::for_test(1) },
        "kind": "knows", "since": "2026-02-01", "until": "2026-02-01",
    }))
    .expect("a relation");
    relation.until = Some(date("2026-01-31"));
    assert!(relation.check().is_err());
    assert!(refused::<Relation>(
        serde_json::to_value(relation).expect("json")
    ));
}

#[test]
fn a_person_has_a_name_or_an_address() {
    let id = AnyId::for_test(1);
    let v = |names: &[&str], addresses: &[&str]| json!({ "id": id, "names": names, "addresses": addresses });
    assert!(!refused::<Person>(v(&["Ann"], &[])));
    assert!(!refused::<Person>(v(&[], &["ann@example.org"])));
    assert!(refused::<Person>(v(&[], &[])));
    let nobody = Person {
        id: person(),
        names: Vec::new(),
        addresses: Vec::new(),
    };
    assert!(nobody.check().is_err());
}
