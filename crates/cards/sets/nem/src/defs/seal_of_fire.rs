use crate::ids::SEAL_OF_FIRE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Seal of Fire: Sacrifice this enchantment: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_FIRE, "Seal of Fire", "{R}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("Sacrifice this enchantment: It deals 2 damage to any target."),
    )
}
