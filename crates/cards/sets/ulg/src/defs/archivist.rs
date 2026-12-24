use crate::ids::ARCHIVIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Archivist: {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHIVIST,
        "Archivist",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)).with_text("{T}: Draw a card."),
    )
}
