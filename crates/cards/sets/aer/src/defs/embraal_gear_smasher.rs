use crate::helpers::*;
use crate::ids::EMBRAAL_GEAR_SMASHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Embraal Gear-Smasher: {T}, Sacrifice an artifact: This creature deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMBRAAL_GEAR_SMASHER,
        "Embraal Gear-Smasher",
        "{2}{R}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().with_type(CardType::Artifact)),
            ],
            vec![],
            each_opponent_damage(2),
        )
        .with_text("{T}, Sacrifice an artifact: This creature deals 2 damage to each opponent."),
    )
}
