//! The family's kinds of id, and whose store a call is about. Every id is
//! the house id form ([`crate::convention::id`]); the kind lives only in the
//! Rust type.

use crate::convention::id::Id;
use serde::{Deserialize, Serialize};

pub use crate::convention::envelope::{EnvelopeId, RunId};
pub use crate::convention::id::AnyId;
pub use crate::convention::party::PersonId;

/// The kinds, as types only.
pub mod kind {
    crate::kind!(Organisation, "organisation");
    crate::kind!(Affiliation, "affiliation");
    crate::kind!(Interaction, "interaction");
    crate::kind!(Note, "note");
    crate::kind!(Relation, "relation");
    crate::kind!(Promise, "promise");
    crate::kind!(FollowUp, "follow_up");
    crate::kind!(Mailbox, "mailbox");
}

pub type OrganisationId = Id<kind::Organisation>;
pub type AffiliationId = Id<kind::Affiliation>;
pub type InteractionId = Id<kind::Interaction>;
pub type NoteId = Id<kind::Note>;
pub type RelationId = Id<kind::Relation>;
pub type PromiseId = Id<kind::Promise>;
pub type FollowUpId = Id<kind::FollowUp>;
/// A shared mailbox, as the mail family identifies it.
pub type MailboxId = Id<kind::Mailbox>;

/// Whose store it is. Nothing of one owner is visible through another.
///
/// JSON: `{"person": "<uuid>"}` or `{"mailbox": "<uuid>"}`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Owner {
    Person(PersonId),
    Mailbox(MailboxId),
}
