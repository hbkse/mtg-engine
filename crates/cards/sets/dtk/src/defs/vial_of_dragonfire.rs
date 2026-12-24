use crate::helpers::*;
use crate::ids::VIAL_OF_DRAGONFIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Vial of Dragonfire: {2}, {T}, Sacrifice this artifact: It deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VIAL_OF_DRAGONFIRE, "Vial of Dragonfire", "{2}").with_ability(
        Ability::activated(
            vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            // Rule 608.2h: it deals the damage by its last known information.
            Effect::damage(2, 0),
        )
        .with_text("{2}, {T}, Sacrifice this artifact: It deals 2 damage to target creature."),
    )
}
