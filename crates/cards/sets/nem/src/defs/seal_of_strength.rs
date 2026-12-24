use crate::ids::SEAL_OF_STRENGTH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Seal of Strength: Sacrifice this enchantment: Target creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_STRENGTH, "Seal of Strength", "{G}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, 3, 3),
        )
        .with_text("Sacrifice this enchantment: Target creature gets +3/+3 until end of turn."),
    )
}
