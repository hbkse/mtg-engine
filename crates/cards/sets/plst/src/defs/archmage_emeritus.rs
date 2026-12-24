use crate::helpers::*;
use crate::ids::ARCHMAGE_EMERITUS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Archmage Emeritus: Magecraft — Whenever you cast or copy an instant or sorcery spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHMAGE_EMERITUS,
        "Archmage Emeritus",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(magecraft(), vec![], Effect::draw(1)).with_text(
            "Magecraft — Whenever you cast or copy an instant or sorcery spell, draw a card.",
        ),
    )
}
