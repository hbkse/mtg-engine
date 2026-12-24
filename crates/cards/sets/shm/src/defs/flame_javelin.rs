use crate::ids::FLAME_JAVELIN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flame Javelin: ({2/R} can be paid with any two mana or with {R}. This card's mana value is 6.)
// Flame Javelin deals 4 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FLAME_JAVELIN, "Flame Javelin", "{2/R}{2/R}{2/R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(4, 0))
}
