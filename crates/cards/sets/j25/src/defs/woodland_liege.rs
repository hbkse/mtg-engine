use crate::ids::WOODLAND_LIEGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Woodland Liege: Whenever a Beast you control enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WOODLAND_LIEGE,
        "Woodland Liege",
        "{2}{G}",
        &["Elf", "Druid", "Noble"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Beast").you_control()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a Beast you control enters, draw a card."),
    )
}
