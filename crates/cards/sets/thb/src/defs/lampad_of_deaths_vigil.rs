use crate::helpers::*;
use crate::ids::LAMPAD_OF_DEATHS_VIGIL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};

// Lampad of Death's Vigil: {1}, Sacrifice a creature: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAMPAD_OF_DEATHS_VIGIL,
        "Lampad of Death's Vigil",
        "{1}{B}",
        &["Nymph"],
        1,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            drain(1),
        )
        .with_text("{1}, Sacrifice a creature: Each opponent loses 1 life and you gain 1 life."),
    )
}
