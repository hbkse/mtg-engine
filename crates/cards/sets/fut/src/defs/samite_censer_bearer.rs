use crate::helpers::*;
use crate::ids::SAMITE_CENSER_BEARER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};

// Samite Censer-Bearer: {W}, Sacrifice this creature: Prevent the next 1 damage that would be dealt to each creature you control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAMITE_CENSER_BEARER,
        "Samite Censer-Bearer",
        "{W}",
        &["Human", "Rebel", "Cleric"],
        1,
        1,
    )
    .with_ability(
        // Rule 615.11: each creature gets its own shield; creatures that
        // enter later aren't protected.
        Ability::activated(
            vec![mana("{W}"), Cost::SacrificeThis],
            vec![],
            DamageShield::to(DamageTo::Each(creatures_you_control()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text("{W}, Sacrifice this creature: Prevent the next 1 damage that would be dealt to each creature you control this turn."),
    )
}
