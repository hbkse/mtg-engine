use crate::ids::FBLTHP_THE_LOST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Fblthp, the Lost: When Fblthp enters, draw a card. If it entered from your library or was cast from your library, draw two cards instead.
// When Fblthp becomes the target of a spell, shuffle Fblthp into its owner's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FBLTHP_THE_LOST,
        "Fblthp, the Lost",
        "{1}{U}",
        &["Homunculus"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::if_else(
            Condition::Any(vec![
                Condition::Happened {
                    event: EventFilter::new(EventKind::ZoneChange)
                        .from(FilterZone::Library)
                        .to(FilterZone::Battlefield)
                        .object(ObjectFilter::attached_self()),
                    window: Window::ThisTurn,
                },
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().cast_from(FilterZone::Library),
                },
            ]),
            Effect::draw(2),
            Effect::draw(1),
        ))
        .with_text("When Fblthp enters, draw a card. If it entered from your library or was cast from your library, draw two cards instead."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Targeted)
                    .object(ObjectFilter::attached_self())
                    .source(ObjectFilter::spell()),
            ),
            vec![],
            Effect::PutIntoLibrary {
                what: Objects::This,
                position: mtg_engine_core::effect::LibraryPosition::Shuffled,
            },
        )
        .with_text("When Fblthp becomes the target of a spell, shuffle Fblthp into its owner's library."),
    )
}
