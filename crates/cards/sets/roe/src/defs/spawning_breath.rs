use crate::helpers::*;
use crate::ids::SPAWNING_BREATH;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spawning Breath: Spawning Breath deals 1 damage to any target. Create a 0/1 colorless Eldrazi Spawn creature token. It has "Sacrifice this token: Add {C}."
pub fn card() -> CardDefinition {
    CardDefinition::instant(SPAWNING_BREATH, "Spawning Breath", "{1}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::damage(1, 0),
            Effect::create_tokens(token("roe", crate::token_ids::ELDRAZI_SPAWN), 1),
        ]),
    )
}
