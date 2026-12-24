use crate::helpers::*;
use crate::ids::DUTIFUL_KNOWLEDGE_SEEKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, LibraryPosition, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Dutiful Knowledge Seeker: Whenever one or more cards are put into a library from anywhere, put a +1/+1 counter on this creature.
// {3}: Put target card from a graveyard on the bottom of its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUTIFUL_KNOWLEDGE_SEEKER,
        "Dutiful Knowledge Seeker",
        "{2}{U}",
        &["Fox", "Spirit"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            // Rule 111.6: a token isn't a card.
            Trigger::OneOrMore(
                EventFilter::new(EventKind::ZoneChange)
                    .to(FilterZone::Library)
                    .object(ObjectFilter::in_zone(FilterZone::Any).token(false)),
            ),
            vec![],
            plus_one_counter_on(Objects::This),
        )
        .with_text("Whenever one or more cards are put into a library from anywhere, put a +1/+1 counter on this creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Bottom,
            },
        )
        .with_text("{3}: Put target card from a graveyard on the bottom of its owner's library."),
    )
}
