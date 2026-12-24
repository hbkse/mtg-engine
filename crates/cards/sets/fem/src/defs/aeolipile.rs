use crate::helpers::*;
use crate::ids::AEOLIPILE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Aeolipile: {1}, {T}, Sacrifice this artifact: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AEOLIPILE, "Aeolipile", "{2}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}, {T}, Sacrifice this artifact: It deals 2 damage to any target."),
    )
}
