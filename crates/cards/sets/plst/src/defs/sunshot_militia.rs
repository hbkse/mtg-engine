use crate::helpers::*;
use crate::ids::SUNSHOT_MILITIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;

// Sunshot Militia: Tap two untapped artifacts and/or creatures you control: This creature deals 1 damage to each opponent. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUNSHOT_MILITIA,
        "Sunshot Militia",
        "{1}{R}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 2)],
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Tap two untapped artifacts and/or creatures you control: This creature deals 1 damage to each opponent. Activate only as a sorcery."),
    )
}
