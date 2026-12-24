use crate::ids::STRANGLE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Strangle: Strangle deals 3 damage to target creature or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRANGLE, "Strangle", "{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::damage(3, 0),
    )
}
