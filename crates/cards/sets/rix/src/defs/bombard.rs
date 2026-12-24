use crate::ids::BOMBARD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bombard: Bombard deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOMBARD, "Bombard", "{2}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(4, 0))
}
