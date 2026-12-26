# crm: the relationships family's root

<!-- ccid:security:begin (rendered by ccid render; do not edit by hand) -->
**Security and dependencies:** watched by Renovate (with OSV vulnerability alerts); an update is merged only when its tests pass. See the [security policy](SECURITY.md).
<!-- ccid:security:end -->

`crm` is the root of the relationships family and its library. It runs nothing
and does no I/O. It holds what the pieces of the family agree on: the house
convention, the ids, the shared nouns, the event names and the types of paged
lists and change feeds. The operations live in the piece of their letter.

## Four layers

```text
 1  our thinking           who the people are and what each keeper keeps
 2  our processes          what reacts to the family's events
 3  common protocols       UUID · RFC 3339 and 9557 time · addr-spec and
                           E.164 · CloudEvents · RFC 9457 · MCP
                           (CONVENTIONS.md)
 4  open source software   whatever stores or serves the data, behind an
                           adapter and replaceable
```

## The model in one page

| Noun | What it is | Kept by |
|---|---|---|
| `Owner` | whose store it is: a person or a shared mailbox. Nothing of one owner is visible through another | |
| `Person` | names and addresses, the short form; `crmb` keeps the full card as JSContact (RFC 9553). Several persons may share an address | `crmb` |
| `Organisation` | name, domains, the organisation it is part of | `crmo` |
| `Affiliation` | who belongs where: person, organisation, role, from, until, source | `crmo` |
| `Node` | the owner, a person or an organisation | |
| `Relation` | a tie between two nodes: kind, since, until, source. Membership is an affiliation | `crmr` |
| `Interaction` | that there was contact: time, kind, direction, people with their part, one or more sources and one line of subject, never a body | `crmj` |
| `Note` | something written down about one or more nodes; not a contact | `crmj` |
| `Promise` | which node owes which what, by when: open, kept or dropped, and since when | `crmf` |
| `FollowUp` | when and why to come back to a person or organisation: once, or every so many days, weeks, months or years | `crmf` |
| `Reference` | a pointer into any other family: family, kind, id. Never a copy of its data | |

Lists are paged by an opaque cursor (`page::PageRequest`, `page::Page`) and
every keeper reports what changed since a cursor (`page::Changes`), each thing
once with its latest change: `changed`, `removed` or `merged` (with `into`).

Events (`change::Change`, types in `change::EventType`): `crm.person.created`,
`crm.person.merged`, `crm.person.split`, `crm.person.erased`,
`crm.interaction.recorded`, `crm.note.written`, `crm.promise.made`,
`crm.promise.kept`, `crm.promise.dropped`, `crm.follow_up.due`. Their data
carries the owner, ids, states and dates, no names, addresses or free text.

**A consumer that keeps anything about a person must act on
`crm.person.erased`.**

Erasing the owner of a store removes the whole store. Erasure follows ids, so
a name written inside another entry's free text (`what`, `why`) is not found
by it: the keeper that offers erasure returns the ids of the entries whose
text mentions one of the person's names, for a decision.

Within one contract major version a reader ignores members and event types it
does not know and passes unknown words on (`page::Open`); a sender sends only
what this crate defines.

The rules on who becomes a person are not here: they are in `crml`.

## The slots

| | meaning |
|---|---|
| a | agent: proposes whom to contact, drafts follow-ups, briefs |
| b | book: the address books, people records served to mail and calendar |
| c | checks, canary, command line: data checks (duplicates, stale records) |
| d | desktop: look up a person |
| e | events: changes for other systems |
| f | follow-ups: cadences, next actions |
| g | gateway: connectors to outside sources of people |
| h | hooks: what comes in from mail, calendar, messengers |
| i | import: vCards, spreadsheets, exports |
| j | journal: the record of contact, every mail, meeting, call and note |
| k | keys: credentials and tokens for outside sources |
| l | library: shared types (person, organisation, interaction) |
| m | monitoring: counts and health |
| n | notify: reminders, birthdays, the daily brief |
| o | organisations: companies and groups of people |
| p | plan: declared fields, tracks, segment rules |
| q | queue: pending sync and enrichment jobs |
| r | relations: the graph, who knows whom |
| s | segments: groups of people by rule, audiences for cmlo |
| t | tracks: pipelines (deals, hiring, fundraising) |
| u | user management: which of us may see which records |
| v | verify: whether contact data still holds |
| w | web: the web interface |
| x | exchange: records crossing our border |
| y | yard: the concepts |
| z | lake zones: the database and lake the records feed |

No slot has operations in this crate; every one is *unstable* here (`l` and
`y` carry no interface).

## Use

```rust
use crm::convention::id::AnyId;
use crm::noun::Reference;
use crm::page::PageRequest;

let source = Reference::new("cml", "message", AnyId::mint()?)?;
assert_eq!(source.family(), "cml");
assert!(PageRequest::first(100).check().is_ok());
# Ok::<(), crm::Refusal>(())
```

## Licence

LGPL-3.0-only WITH LGPL-3.0-linking-exception; see [LICENSE.md](LICENSE.md).
