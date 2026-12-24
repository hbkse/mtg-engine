use crate::helpers::*;
use crate::ids::AZURE_MAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Azure Mage: {3}{U}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZURE_MAGE,
        "Azure Mage",
        "{1}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{U}")], vec![], Effect::draw(1))
            .with_text("{3}{U}: Draw a card."),
    )
}
