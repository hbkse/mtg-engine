use crate::ids::BREATH_OF_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Breath of Fire: Breath of Fire deals 2 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREATH_OF_FIRE, "Breath of Fire", "{1}{R}")
        .spell(vec![TargetSpec::creature()], Effect::damage(2, 0))
}
