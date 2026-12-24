use crate::helpers::*;
use crate::ids::DOCKSIDE_CHEF;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Dockside Chef: {1}{B}, Sacrifice an artifact or creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOCKSIDE_CHEF,
        "Dockside Chef",
        "{B}",
        &["Human", "Citizen"],
        1,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{B}"),
                Cost::SacrificeMatching(artifact_or_creature()),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Sacrifice an artifact or creature: Draw a card."),
    )
}
