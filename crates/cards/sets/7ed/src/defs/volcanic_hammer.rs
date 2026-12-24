use crate::ids::VOLCANIC_HAMMER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Volcanic Hammer: Volcanic Hammer deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_HAMMER, "Volcanic Hammer", "{1}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
