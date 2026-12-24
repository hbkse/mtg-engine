use crate::helpers::*;
use crate::ids::ELVISH_ARCHIVIST;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Elvish Archivist: Whenever one or more artifacts you control enter, put two +1/+1 counters on this creature. This ability triggers only once each turn.
// Whenever one or more enchantments you control enter, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELVISH_ARCHIVIST,
        "Elvish Archivist",
        "{1}{G}",
        &["Elf", "Artificer"],
        0,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control(),
            )),
            vec![],
            plus_one(Objects::This, 2),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever one or more artifacts you control enter, put two +1/+1 counters on this creature. This ability triggers only once each turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(EventFilter::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Enchantment)
                    .you_control(),
            )),
            vec![],
            Effect::draw(1),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever one or more enchantments you control enter, draw a card. This ability triggers only once each turn."),
    )
}
