//! The events of the family, as the `data` of house envelopes
//! ([`crate::convention::envelope::Envelope`]).
//!
//! Types are `crm.<noun>.<past verb>`. Payloads carry the owner, ids, states
//! and dates only: no names, addresses or free text. A receiver that needs
//! them reads the noun through an authorised operation. A consumer that
//! keeps anything about a person must act on `crm.person.erased`.
//!
//! A reader of a later release's events ignores members and types it does
//! not know ([`EventType::from_kind`] gives `None`) and takes values as
//! [`Open`](crate::convention::page::Open). What is sent is a [`Change`].

use crate::convention::agent::Context;
use crate::convention::envelope::{Actor, Cause, Envelope, EnvelopeId, RunId, Source};
use crate::convention::id::AnyId;
use crate::convention::page::Open;
use crate::convention::time::{Date, Instant};
use crate::id::*;
use crate::noun::{Direction, InteractionKind, Node, Participant};
use serde_json::json;

/// The event types of the family.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EventType {
    PersonCreated,
    PersonMerged,
    PersonSplit,
    PersonErased,
    InteractionRecorded,
    NoteWritten,
    PromiseMade,
    PromiseKept,
    PromiseDropped,
    FollowUpDue,
}

impl EventType {
    pub const ALL: [EventType; 10] = [
        EventType::PersonCreated,
        EventType::PersonMerged,
        EventType::PersonSplit,
        EventType::PersonErased,
        EventType::InteractionRecorded,
        EventType::NoteWritten,
        EventType::PromiseMade,
        EventType::PromiseKept,
        EventType::PromiseDropped,
        EventType::FollowUpDue,
    ];

    /// The CloudEvents `type`.
    pub fn kind(self) -> &'static str {
        match self {
            EventType::PersonCreated => "crm.person.created",
            EventType::PersonMerged => "crm.person.merged",
            EventType::PersonSplit => "crm.person.split",
            EventType::PersonErased => "crm.person.erased",
            EventType::InteractionRecorded => "crm.interaction.recorded",
            EventType::NoteWritten => "crm.note.written",
            EventType::PromiseMade => "crm.promise.made",
            EventType::PromiseKept => "crm.promise.kept",
            EventType::PromiseDropped => "crm.promise.dropped",
            EventType::FollowUpDue => "crm.follow_up.due",
        }
    }

    /// The type of that name; `None` for one this release does not know,
    /// which a reader passes over.
    pub fn from_kind(kind: &str) -> Option<EventType> {
        EventType::ALL.into_iter().find(|e| e.kind() == kind)
    }

    /// The slot that emits it.
    pub fn slot(self) -> char {
        match self {
            EventType::PersonCreated
            | EventType::PersonMerged
            | EventType::PersonSplit
            | EventType::PersonErased => 'b',
            EventType::InteractionRecorded | EventType::NoteWritten => 'j',
            EventType::PromiseMade
            | EventType::PromiseKept
            | EventType::PromiseDropped
            | EventType::FollowUpDue => 'f',
        }
    }
}

/// What happened, in one owner's store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    PersonCreated {
        owner: Owner,
        person: PersonId,
    },
    /// `merged` now answers as `person`.
    PersonMerged {
        owner: Owner,
        person: PersonId,
        merged: PersonId,
    },
    /// `person` was merged into `from` and is its own again.
    PersonSplit {
        owner: Owner,
        person: PersonId,
        from: PersonId,
    },
    /// Everything about the person is gone; `merged` are the other ids they
    /// answered to. A consumer that keeps anything about a person must act
    /// on this.
    PersonErased {
        owner: Owner,
        person: PersonId,
        merged: Vec<PersonId>,
    },
    InteractionRecorded {
        owner: Owner,
        interaction: InteractionId,
        kind: Open<InteractionKind>,
        direction: Direction,
        at: Instant,
        people: Vec<Participant>,
    },
    NoteWritten {
        owner: Owner,
        note: NoteId,
        at: Instant,
        about: Vec<Node>,
    },
    PromiseMade {
        owner: Owner,
        promise: PromiseId,
        by: Node,
        to: Node,
        due: Option<Date>,
    },
    PromiseKept {
        owner: Owner,
        promise: PromiseId,
        on: Date,
    },
    PromiseDropped {
        owner: Owner,
        promise: PromiseId,
        on: Date,
    },
    FollowUpDue {
        owner: Owner,
        follow_up: FollowUpId,
        about: Node,
        due: Date,
    },
}

impl Change {
    pub fn event_type(&self) -> EventType {
        match self {
            Change::PersonCreated { .. } => EventType::PersonCreated,
            Change::PersonMerged { .. } => EventType::PersonMerged,
            Change::PersonSplit { .. } => EventType::PersonSplit,
            Change::PersonErased { .. } => EventType::PersonErased,
            Change::InteractionRecorded { .. } => EventType::InteractionRecorded,
            Change::NoteWritten { .. } => EventType::NoteWritten,
            Change::PromiseMade { .. } => EventType::PromiseMade,
            Change::PromiseKept { .. } => EventType::PromiseKept,
            Change::PromiseDropped { .. } => EventType::PromiseDropped,
            Change::FollowUpDue { .. } => EventType::FollowUpDue,
        }
    }

    /// The CloudEvents `type`.
    pub fn kind(&self) -> &'static str {
        self.event_type().kind()
    }

    /// The slot that emits it.
    pub fn slot(&self) -> char {
        self.event_type().slot()
    }

    /// The noun the event is about.
    pub fn subject(&self) -> AnyId {
        match self {
            Change::PersonCreated { person, .. }
            | Change::PersonMerged { person, .. }
            | Change::PersonSplit { person, .. }
            | Change::PersonErased { person, .. } => person.any(),
            Change::InteractionRecorded { interaction, .. } => interaction.any(),
            Change::NoteWritten { note, .. } => note.any(),
            Change::PromiseMade { promise, .. }
            | Change::PromiseKept { promise, .. }
            | Change::PromiseDropped { promise, .. } => promise.any(),
            Change::FollowUpDue { follow_up, .. } => follow_up.any(),
        }
    }

    /// The payload: ids, states and dates only.
    pub fn data(&self) -> serde_json::Value {
        match self {
            Change::PersonCreated { owner, person } => {
                json!({ "owner": owner, "person": person })
            }
            Change::PersonMerged {
                owner,
                person,
                merged,
            } => json!({ "owner": owner, "person": person, "merged": merged }),
            Change::PersonSplit {
                owner,
                person,
                from,
            } => json!({ "owner": owner, "person": person, "from": from }),
            Change::PersonErased {
                owner,
                person,
                merged,
            } => json!({ "owner": owner, "person": person, "merged": merged }),
            Change::InteractionRecorded {
                owner,
                interaction,
                kind,
                direction,
                at,
                people,
            } => json!({
                "owner": owner, "interaction": interaction, "kind": kind,
                "direction": direction, "at": at, "people": people,
            }),
            Change::NoteWritten {
                owner,
                note,
                at,
                about,
            } => json!({ "owner": owner, "note": note, "at": at, "about": about }),
            Change::PromiseMade {
                owner,
                promise,
                by,
                to,
                due,
            } => {
                let mut data = json!({ "owner": owner, "promise": promise, "by": by, "to": to });
                if let Some(due) = due {
                    data["due"] = json!(due.to_string());
                }
                data
            }
            Change::PromiseKept { owner, promise, on }
            | Change::PromiseDropped { owner, promise, on } => {
                json!({ "owner": owner, "promise": promise, "on": on.to_string() })
            }
            Change::FollowUpDue {
                owner,
                follow_up,
                about,
                due,
            } => json!({
                "owner": owner, "followUp": follow_up, "about": about,
                "due": due.to_string(),
            }),
        }
    }

    /// The envelope of this change, made in a call's context.
    pub fn envelope(
        &self,
        cx: &Context,
        at: Instant,
        adapter: Option<&str>,
    ) -> crate::Result<Envelope> {
        self.envelope_with(cx.actor.clone(), cx.cause.clone(), cx.run, at, adapter)
    }

    /// The envelope of a change no call made (something arriving, a clock).
    pub fn envelope_with(
        &self,
        actor: Actor,
        cause: Cause,
        run: Option<RunId>,
        at: Instant,
        adapter: Option<&str>,
    ) -> crate::Result<Envelope> {
        let e = Envelope {
            id: EnvelopeId::mint()?,
            at,
            source: Source::new("crm", self.slot(), adapter),
            kind: self.kind().to_owned(),
            subject: self.subject(),
            cause,
            run,
            actor,
            contract: crate::CONTRACT_MAJOR,
            data: self.data(),
        };
        e.check()?;
        Ok(e)
    }
}
