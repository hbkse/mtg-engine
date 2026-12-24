use crate::helpers::*;
use crate::ids::SHIPWRECK_SIFTERS;
use mtg_engine_core::ability::{Ability, KeywordAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shipwreck Sifters: When this creature enters, draw a card, then discard a card.
// Whenever you discard a Spirit card or a card with disturb, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIPWRECK_SIFTERS,
        "Shipwreck Sifters",
        "{1}{U}",
        &["Spirit"],
        1,
        2,
    )
    .with_ability(
        Ability::when_enters(loot())
            .with_text("When this creature enters, draw a card, then discard a card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::discarded(Who::You).object(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).subtype("Spirit"),
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_keyword_ability(KeywordAbility::Disturb, true),
                    ]),
                ),
            ),
            vec![],
            plus_one_counter(mtg_engine_core::effect::Objects::This),
        )
        .with_text("Whenever you discard a Spirit card or a card with disturb, put a +1/+1 counter on this creature."),
    )
}
