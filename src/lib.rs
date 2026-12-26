//! The relationships family's root: what every piece of the family agrees
//! on about who the people are, how they are connected, when there was
//! contact and what is owed.
//!
//! It runs nothing and does no I/O. It holds:
//!
//! * the house convention as this family implements it ([`convention`]);
//! * the family's ids, [`Owner`] and shared nouns ([`id`], [`noun`]);
//! * the types of paged lists and change feeds ([`page`]);
//! * the event names and their envelope ([`change`]).
//!
//! The operations live in the piece of their letter, not here. Every store
//! belongs to one [`Owner`], and every read and write names it.
//!
//! The nouns hold personal data: their `Debug` output does not belong in a
//! log.

pub mod change;
pub mod convention;
pub mod id;
pub mod noun;
pub mod page;

pub use convention::Result;
pub use convention::agent::{Code, Refusal};
pub use id::Owner;

/// The version of the contract.
pub const CONTRACT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// The major version events carry (0 until 1.0).
pub const CONTRACT_MAJOR: u16 = 0;

/// How settled a slot's interface is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stability {
    /// Operations are written down and tested; they may still change
    /// before 1.0, with a version bump. No slot is here yet: the
    /// operations are written in the pieces.
    Draft,
    /// Only the promise is written down; operations are written when
    /// something first needs them.
    Unstable,
    /// The letter carries no trait (shared code, the concepts).
    NoInterface,
}

/// The 26 slots of the family, one per letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Slot {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,
}

impl Slot {
    /// Every slot, in letter order.
    pub const ALL: [Slot; 26] = [
        Slot::A,
        Slot::B,
        Slot::C,
        Slot::D,
        Slot::E,
        Slot::F,
        Slot::G,
        Slot::H,
        Slot::I,
        Slot::J,
        Slot::K,
        Slot::L,
        Slot::M,
        Slot::N,
        Slot::O,
        Slot::P,
        Slot::Q,
        Slot::R,
        Slot::S,
        Slot::T,
        Slot::U,
        Slot::V,
        Slot::W,
        Slot::X,
        Slot::Y,
        Slot::Z,
    ];

    /// The slot's letter.
    pub fn letter(self) -> char {
        (b'a' + self as u8) as char
    }

    /// The slot's piece name: the family prefix and the letter.
    pub fn piece(self) -> String {
        format!("crm{}", self.letter())
    }

    /// The meaning of the letter.
    pub fn promise(self) -> &'static str {
        match self {
            Slot::A => "agent: proposes whom to contact, drafts follow-ups, briefs",
            Slot::B => "book: the address books, people records served to mail and calendar",
            Slot::C => "checks, canary, command line: data checks (duplicates, stale records)",
            Slot::D => "desktop: look up a person",
            Slot::E => "events: changes for other systems",
            Slot::F => "follow-ups: cadences, next actions",
            Slot::G => "gateway: connectors to outside sources of people",
            Slot::H => "hooks: what comes in from mail, calendar, messengers",
            Slot::I => "import: vCards, spreadsheets, exports",
            Slot::J => "journal: the record of contact, every mail, meeting, call and note",
            Slot::K => "keys: credentials and tokens for outside sources",
            Slot::L => "library: shared types (person, organisation, interaction)",
            Slot::M => "monitoring: counts and health",
            Slot::N => "notify: reminders, birthdays, the daily brief",
            Slot::O => "organisations: companies and groups of people",
            Slot::P => "plan: declared fields, tracks, segment rules",
            Slot::Q => "queue: pending sync and enrichment jobs",
            Slot::R => "relations: the graph, who knows whom",
            Slot::S => "segments: groups of people by rule, audiences for cmlo",
            Slot::T => "tracks: pipelines (deals, hiring, fundraising)",
            Slot::U => "user management: which of us may see which records",
            Slot::V => "verify: whether contact data still holds",
            Slot::W => "web: the web interface",
            Slot::X => "exchange: records crossing our border",
            Slot::Y => "yard: the concepts",
            Slot::Z => "lake zones: the database and lake the records feed",
        }
    }

    /// How settled the slot's interface is.
    pub fn stability(self) -> Stability {
        match self {
            Slot::L | Slot::Y => Stability::NoInterface,
            _ => Stability::Unstable,
        }
    }
}

/// The examples of the README are tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
