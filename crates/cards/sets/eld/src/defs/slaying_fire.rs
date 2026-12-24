use crate::helpers::*;
use crate::ids::SLAYING_FIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Slaying Fire: Slaying Fire deals 3 damage to any target.
// Adamant — If at least three red mana was spent to cast this spell, it deals 4 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLAYING_FIRE, "Slaying Fire", "{2}{R}").spell(
        vec![TargetSpec::any_target()],
        Effect::if_else(
            adamant(ManaType::Red),
            Effect::damage(4, 0),
            Effect::damage(3, 0),
        ),
    )
}
