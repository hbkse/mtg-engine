use crate::helpers::*;
use crate::ids::TEMPEST_HART_SCAN_THE_CLOUDS;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Tempest Hart: Trample
// Whenever you cast a spell with mana value 5 or greater, put a +1/+1 counter on this creature.
// // Scan the Clouds: Draw two cards, then discard two cards. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPEST_HART_SCAN_THE_CLOUDS,
        "Tempest Hart",
        "{3}{G}",
        &["Elemental", "Elk"],
        3,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(5)),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you cast a spell with mana value 5 or greater, put a +1/+1 counter on this creature."),
    )
    .with_adventure(
        CardDefinition::instant(TEMPEST_HART_SCAN_THE_CLOUDS, "Scan the Clouds", "{1}{U}")
            .with_subtypes(&["Adventure"])
            .spell(vec![], draw_then_discard(2, 2)),
    )
}
