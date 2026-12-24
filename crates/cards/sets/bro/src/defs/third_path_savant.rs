use crate::helpers::*;
use crate::ids::THIRD_PATH_SAVANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Third Path Savant: {7}: Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THIRD_PATH_SAVANT,
        "Third Path Savant",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(vec![mana("{7}")], vec![], Effect::draw(2))
            .with_text("{7}: Draw two cards."),
    )
}
