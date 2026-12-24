use crate::ids::CLEANSING_SCREECH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Cleansing Screech: Cleansing Screech deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CLEANSING_SCREECH, "Cleansing Screech", "{4}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
