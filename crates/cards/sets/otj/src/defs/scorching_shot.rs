use crate::ids::SCORCHING_SHOT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Scorching Shot: Scorching Shot deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCORCHING_SHOT, "Scorching Shot", "{R}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
